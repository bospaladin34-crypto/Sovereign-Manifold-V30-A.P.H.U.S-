---
trigger: glob
globs: "04_edge_silicon/**/*"
description: "Dual-Phone Android NDK/Compose APK (MainActivity.kt, v75.0.0 versionCode=82) rules for Pixel 10 (<DYNAMIC_ADB_SERIAL>) and Pixel 8 (<DYNAMIC_ADB_SERIAL> / Wi-Fi Direct ADB)."
---
# Dual-Pixel Edge Silicon & NDK APK Rules (ACT-Omega v75.0.0 | CHAIN 448 | 1,075 / 1,075 QED)

1. **100% Mobile Cockpit & Widget Preservation (`v75.0.0`, `versionCode=82`)**:
   - Preserve all 15 Mobile Telemetry Cards (Card #8 `1,075 / 1,075` Lean 4 QED), the 60 FPS Stiefel Scope & Oscilloscope, the `16x130` (`2,080`-Cacheline) Heatmap, the Top Lens Bar (`ALL`, `CARDS`, `SCOPES`, `TOOLS`, `BUS+E:`), the Gemini + Win11 Mica + M3 mobile header & artwork cards, and all `ToolButton603010` rows (`T01..T448` / `CHAIN 448`) in `MainActivity.kt`.

2. **Strict 2-Mirror Source & 4-Target APK Lockstep**:
   - Always keep both **2** copies of `MainActivity.kt` in 1:1 byte-identical lockstep (same SHA-256; orphaned `pixel10_ndk_app/src/main` remains retired):
     1. `04_edge_silicon/pixel10_ndk_app/MainActivity.kt`
     2. `04_edge_silicon/pixel10_ndk_app/app/src/main/java/com/actomega/manifold/MainActivity.kt`
   - Maintain canonical `app/src/main/res/layout/sovereign_heatmap_widget.xml`, `app/src/main/res/values/strings.xml`, and `app/src/main/AndroidManifest.xml` under `:app`.
   - Mirror the built `app-debug.apk` to all **4** canonical APK targets:
     1. `releases/ACT-Omega-v75.0.0-Pixel10-Sovereign.apk`
     2. `04_edge_silicon/ACT-Omega-Pixel10-Sovereign.apk`
     3. `docs/ACT-Omega-Pixel10-Sovereign.apk`
     4. `03_vault/ota/act_omega_manifold_latest.apk`

3. **Dual-Pixel Build, USB + Wi-Fi Direct ADB Discovery & Install Recipe**:
   - Build in `04_edge_silicon/pixel10_ndk_app` via `.\gradlew.bat assembleDebug --console=plain`.
   - Discover **Pixel 10** via USB serial `<DYNAMIC_ADB_SERIAL>` (`S48..S63`, `49,152` CLs) and **Pixel 8** via either USB serial `<DYNAMIC_ADB_SERIAL>` or Wi-Fi Direct ADB (`192.168.*` / `adb-<DYNAMIC_ADB_SERIAL>*`, `S64..S79`, `32,768` CLs, `4.00 MB` L2 SHM).
   - Install via `adb -s <dev> install -r -d app\build\outputs\apk\debug\app-debug.apk` and broadcast widget refresh: `adb -s <dev> shell am broadcast -a com.actomega.manifold.ACTION_REFRESH_HEATMAP -n com.actomega.manifold/.SovereignHeatmapWidgetProvider`.

4. **HARD CONSTRAINT (MUSE MANDATE)**:
   - **"If it is not measured, calculated or computed, it DOES NOT ship, full stop."** All mobile heatmap cells must derive from `loadMeasuredE8zAsset(context)` + live `sector_norms_csv` telemetry; when offline, explicitly indicate fallback state without fabricating sensor metrics.
