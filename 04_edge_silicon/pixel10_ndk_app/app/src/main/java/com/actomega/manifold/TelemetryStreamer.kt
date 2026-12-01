package com.actomega.manifold

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.net.wifi.WifiManager
import kotlinx.coroutines.*
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.channels.Channel
import java.io.OutputStreamWriter
import java.io.PrintWriter
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.net.URL

class TelemetryStreamer(
    private val context: Context? = null,
    private val loopbackIp: String = "127.0.0.1",
    private val wifiLanIp: String? = null,
    private val port: Int = 8098
) {
    companion object {
        const val TAILSCALE_MAGICDNS_HOST = "garlock00"
        const val TAILSCALE_MAGICDNS_HTTP_URL = "http://garlock00:8097"
        private const val PREFS_FILE = "act_omega_vesper_prefs"
        private const val KEY_TAILSCALE_URL = "act_omega_tailscale_host_url"
    }

    private val channel = Channel<String>(capacity = 256, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    private var job: Job? = null
    var isConnected: Boolean = false
        private set

    @Volatile
    var activeHostIp: String = loopbackIp
        private set

    @Volatile
    var activeBearerStatus: String = "UNMEASURED/OFFLINE"
        private set

    @Volatile
    private var discoveredIp: String? = null

    private var multicastLock: WifiManager.MulticastLock? = null
    private var nsdManager: NsdManager? = null

    fun readCustomTailscaleUrl(): String {
        val ctx = context ?: return ""
        val raw = ctx.getSharedPreferences(PREFS_FILE, Context.MODE_PRIVATE)
            .getString(KEY_TAILSCALE_URL, "")
            ?.trim()
            .orEmpty()
            .trimEnd('/')
        if (raw.isEmpty()) return ""
        return if (raw.startsWith("http://", ignoreCase = true) || raw.startsWith("https://", ignoreCase = true)) {
            raw
        } else {
            "http://$raw"
        }
    }

    private fun extractHostOnly(rawUrl: String): String {
        if (rawUrl.isBlank()) return ""
        return try {
            URL(rawUrl).host.orEmpty()
        } catch (_: Throwable) {
            rawUrl.substringAfter("://").substringBefore("/").substringBefore(":")
        }
    }

    fun buildHttpBearerCandidates(): List<String> {
        val customTsUrl = readCustomTailscaleUrl()
        val candidates = mutableListOf(
            "http://127.0.0.1:8097",
            "http://garlock00:8097"
        )
        if (customTsUrl.isNotBlank() && !candidates.contains(customTsUrl)) {
            candidates.add(customTsUrl)
        }
        discoveredIp?.takeIf { it.isNotBlank() }?.let { ip ->
            val lanDiscovered = "http://$ip:8097"
            if (!candidates.contains(lanDiscovered)) candidates.add(lanDiscovered)
        }
        wifiLanIp?.takeIf { it.isNotBlank() }?.let { ip ->
            val lanConfigured = "http://$ip:8097"
            if (!candidates.contains(lanConfigured)) candidates.add(lanConfigured)
        }
        candidates.add("http://192.168.137.1:8097")
        candidates.add("http://192.168.44.1:8097")
        candidates.add("https://api.act-omega-net.dev")
        candidates.add("https://act-omega-net.dev")
        return candidates.distinct()
    }

    private fun buildSocketHostCandidates(): List<String> {
        val customTsHost = extractHostOnly(readCustomTailscaleUrl())
        val hosts = mutableListOf(
            loopbackIp,
            TAILSCALE_MAGICDNS_HOST
        )
        if (customTsHost.isNotBlank() && !hosts.contains(customTsHost)) {
            hosts.add(customTsHost)
        }
        discoveredIp?.takeIf { it.isNotBlank() }?.let { if (!hosts.contains(it)) hosts.add(it) }
        wifiLanIp?.takeIf { it.isNotBlank() }?.let { if (!hosts.contains(it)) hosts.add(it) }
        if (!hosts.contains("192.168.137.1")) hosts.add("192.168.137.1")
        if (!hosts.contains("192.168.44.1")) hosts.add("192.168.44.1")
        return hosts.distinct()
    }

    private fun fallbackPostViaHttpBearers(line: String): Boolean {
        val telemetryKey = context?.let { SovereignOtaSelfUpdater.readLocalTelemetryKey(it) }.orEmpty()
        for (base in buildHttpBearerCandidates()) {
            try {
                val isEdgeWan = base.startsWith("https://", ignoreCase = true)
                val targetPath = if (isEdgeWan) "/api/v1/StateGraph" else "/api/v1/telemetry"
                if (!isEdgeWan && telemetryKey.length >= 24 && line.trimStart().startsWith("{")) {
                    try {
                        val postConn = (URL("$base/api/v1/telemetry/ingest").openConnection() as HttpURLConnection).apply {
                            connectTimeout = 900
                            readTimeout = 1500
                            requestMethod = "POST"
                            doOutput = true
                            setRequestProperty("Content-Type", "application/json; charset=utf-8")
                            setRequestProperty("X-Sovereign-Telemetry-Key", telemetryKey)
                        }
                        OutputStreamWriter(postConn.outputStream, Charsets.UTF_8).use { it.write(line) }
                        if (postConn.responseCode in 200..299) {
                            activeHostIp = base
                            activeBearerStatus = base
                            isConnected = true
                            return true
                        }
                    } catch (_: Exception) {
                    }
                }
                val probeConn = (URL("$base$targetPath").openConnection() as HttpURLConnection).apply {
                    connectTimeout = if (isEdgeWan) 1500 else 700
                    readTimeout = if (isEdgeWan) 2000 else 1200
                    requestMethod = "GET"
                }
                if (probeConn.responseCode in 200..299) {
                    probeConn.inputStream.bufferedReader().use { it.readText() }
                    activeHostIp = base
                    activeBearerStatus = base
                    isConnected = true
                    return true
                }
            } catch (_: Exception) {
            }
        }
        activeBearerStatus = "UNMEASURED/OFFLINE"
        isConnected = false
        return false
    }

    private fun startDiscovery() {
        if (context != null) {
            try {
                val wifi = context.applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
                multicastLock = wifi?.createMulticastLock("actomega_mDNS")?.apply {
                    setReferenceCounted(true)
                    acquire()
                }

                nsdManager = context.getSystemService(Context.NSD_SERVICE) as? NsdManager
                val listener = object : NsdManager.DiscoveryListener {
                    override fun onDiscoveryStarted(regType: String) {}
                    override fun onServiceFound(service: NsdServiceInfo) {
                        try {
                            nsdManager?.resolveService(service, object : NsdManager.ResolveListener {
                                override fun onResolveFailed(serviceInfo: NsdServiceInfo, errorCode: Int) {}
                                override fun onServiceResolved(serviceInfo: NsdServiceInfo) {
                                    val host = serviceInfo.host?.hostAddress
                                    if (!host.isNullOrBlank()) {
                                        discoveredIp = host
                                    }
                                }
                            })
                        } catch (_: Exception) {}
                    }
                    override fun onServiceLost(service: NsdServiceInfo) {}
                    override fun onDiscoveryStopped(serviceType: String) {}
                    override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {}
                    override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}
                }
                nsdManager?.discoverServices("_actomega._tcp", NsdManager.PROTOCOL_DNS_SD, listener)
            } catch (_: Exception) {}
        }

        // Parallel fast UDP broadcast probe on port 8098
        CoroutineScope(Dispatchers.IO).launch {
            try {
                val socket = DatagramSocket()
                socket.broadcast = true
                socket.soTimeout = 1500
                val data = "ACTOMEGA_DISCOVERY".toByteArray()
                val packet = DatagramPacket(data, data.size, InetAddress.getByName("255.255.255.255"), port)
                socket.send(packet)

                val buf = ByteArray(128)
                val reply = DatagramPacket(buf, buf.size)
                socket.receive(reply)
                val replyStr = String(reply.data, 0, reply.length)
                if (replyStr.startsWith("ACTOMEGA_HOST")) {
                    discoveredIp = reply.address.hostAddress
                }
                socket.close()
            } catch (_: Exception) {}
        }
    }

    fun start() {
        startDiscovery()
        job = CoroutineScope(Dispatchers.IO).launch {
            var socket: Socket? = null
            var writer: PrintWriter? = null

            while (isActive) {
                val line = channel.receive()

                if (socket == null || socket.isClosed || !socket.isConnected || writer == null) {
                    var connectedSock: Socket? = null
                    for (hostCandidate in buildSocketHostCandidates()) {
                        try {
                            val s = Socket()
                            s.tcpNoDelay = true
                            s.keepAlive = true
                            s.soTimeout = 3000
                            val timeoutMs = if (hostCandidate == loopbackIp) 300 else 750
                            s.connect(InetSocketAddress(hostCandidate, port), timeoutMs)
                            activeHostIp = hostCandidate
                            activeBearerStatus = "TCP:$hostCandidate:$port"
                            connectedSock = s
                            break
                        } catch (_: Exception) {
                        }
                    }
                    if (connectedSock != null) {
                        socket = connectedSock
                        writer = PrintWriter(connectedSock.getOutputStream(), true)
                        isConnected = true
                    } else {
                        socket = null
                        writer = null
                        if (!fallbackPostViaHttpBearers(line)) {
                            delay(500)
                        }
                        continue
                    }
                }

                try {
                    writer?.println(line)
                    if (writer?.checkError() == true) {
                        throw java.io.IOException("Socket stream error")
                    }
                    isConnected = true
                } catch (_: Exception) {
                    try { socket?.close() } catch (_: Exception) {}
                    socket = null
                    writer = null
                    fallbackPostViaHttpBearers(line)
                }
            }
        }
    }

    fun enqueue(seq: Long, bx: Float, by: Float, bz: Float) {
        val line = "$seq,${System.currentTimeMillis()},$bx,$by,$bz"
        channel.trySend(line)
    }

    fun enqueue(line: String) {
        channel.trySend(line)
    }

    fun post(packetJson: String) {
        channel.trySend(packetJson)
    }

    fun stop() {
        job?.cancel()
        job = null
        isConnected = false
        activeBearerStatus = "UNMEASURED/OFFLINE"
        try {
            multicastLock?.release()
        } catch (_: Exception) {}
    }
}
