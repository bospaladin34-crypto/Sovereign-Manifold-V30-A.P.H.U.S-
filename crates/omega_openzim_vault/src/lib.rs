#![forbid(unsafe_code)]
#![deny(warnings)]

//! ACT-Omega v75.0.0 (`Stage C` Planetary Knowledge Lattice):
//! Zero-unpack pure-Rust `OpenZIM` (`ZIM\x04` v5 / v6.1) random-access B-tree reader,
//! lock-free `FileExt::seek_read` cluster decompressor (`zstd` + `xz`/uncompressed),
//! HTML-to-Markdown/code cleaner, multimodal image byte slicer, and `32-byte`
//! `KuroANN` `128D` INT8 `SH4Z` pointer indexer.

use rayon::prelude::*;
use std::fs::File;
use std::io::Cursor;
#[cfg(windows)]
use std::os::windows::fs::FileExt;
use std::path::{Path, PathBuf};

pub const ZIM_MAGIC_NUMBER: u32 = 0x044D_495A; // "ZIM\x04" little-endian (72173914)
pub const ZIM_HEADER_BYTES: usize = 80;
pub const ZIM_MIME_REDIRECT: u16 = 0xFFFF;
pub const ZIM_MIME_LINK_TARGET: u16 = 0xFFFE;
pub const ZIM_MIME_DELETED: u16 = 0xFFFD;
pub const ZIM_MAX_REDIRECT_HOPS: usize = 8;
pub const ZIM_MAX_CLUSTER_RAW_BYTES: usize = 128 * 1024 * 1024; // 128 MiB safety bound

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZimHeader {
    pub major_version: u16,
    pub minor_version: u16,
    pub uuid: [u8; 16],
    pub entry_count: u32,
    pub cluster_count: u32,
    pub url_ptr_pos: u64,
    pub title_ptr_pos: u64,
    pub cluster_ptr_pos: u64,
    pub mime_list_pos: u64,
    pub main_page: u32,
    pub layout_page: u32,
    pub checksum_pos: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZimEntryPayload {
    Content {
        cluster_idx: u32,
        blob_idx: u32,
    },
    Redirect {
        target_entry_idx: u32,
    },
    Special,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZimDirEntry {
    pub entry_idx: u32,
    pub mime_id: u16,
    pub namespace: u8,
    pub revision: u32,
    pub url: String,
    pub title: String,
    pub payload: ZimEntryPayload,
}

/// Compact 32-byte pointer linking a `128D` INT8 `KuroANN` vector directly to an
/// unextracted `OpenZIM` cluster + blob on `E:\` or `F:\`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZimKuroAnnRecord {
    pub url_fnv64: u64,
    pub entry_idx: u32,
    pub cluster_idx: u32,
    pub blob_idx: u32,
    pub clean_len: u32,
    pub title_fnv32: u32,
    pub domain_id: u16,
    pub zim_id: u8,
    pub mime_kind: u8, // 1 = text/html, 2 = text/plain, 3 = image/*
}

pub struct ZimArchive {
    path: PathBuf,
    file: File,
    file_len: u64,
    pub header: ZimHeader,
    pub mime_types: Vec<String>,
}

fn read_exact_at(file: &File, mut buf: &mut [u8], mut offset: u64) -> Result<(), String> {
    assert!(!buf.is_empty());
    while !buf.is_empty() {
        #[cfg(windows)]
        let n = file
            .seek_read(buf, offset)
            .map_err(|e| format!("ZIM_SEEK_READ_ERR_AT_{}: {}", offset, e))?;
        #[cfg(not(windows))]
        let n = {
            use std::io::{Read, Seek, SeekFrom};
            let mut f_clone = file
                .try_clone()
                .map_err(|e| format!("ZIM_CLONE_ERR: {}", e))?;
            f_clone
                .seek(SeekFrom::Start(offset))
                .map_err(|e| format!("ZIM_SEEK_ERR: {}", e))?;
            f_clone
                .read(buf)
                .map_err(|e| format!("ZIM_READ_ERR: {}", e))?
        };
        if n == 0 {
            return Err(format!("ZIM_UNEXPECTED_EOF_AT_{}", offset));
        }
        buf = &mut buf[n..];
        offset += n as u64;
    }
    Ok(())
}

fn read_u16_le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn read_u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn read_u64_le(b: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        b[off],
        b[off + 1],
        b[off + 2],
        b[off + 3],
        b[off + 4],
        b[off + 5],
        b[off + 6],
        b[off + 7],
    ])
}

pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

impl ZimArchive {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        assert_eq!(std::mem::size_of::<ZimKuroAnnRecord>(), 32);
        let pb = path.as_ref().to_path_buf();
        let file = File::open(&pb).map_err(|e| format!("ZIM_OPEN_ERR({}): {}", pb.display(), e))?;
        let meta = file
            .metadata()
            .map_err(|e| format!("ZIM_META_ERR({}): {}", pb.display(), e))?;
        let file_len = meta.len();
        if file_len < ZIM_HEADER_BYTES as u64 {
            return Err(format!("ZIM_TOO_SMALL: {} bytes", file_len));
        }

        let mut hdr_buf = [0u8; ZIM_HEADER_BYTES];
        read_exact_at(&file, &mut hdr_buf, 0)?;
        let magic = read_u32_le(&hdr_buf, 0);
        if magic != ZIM_MAGIC_NUMBER {
            return Err(format!("ZIM_BAD_MAGIC: 0x{:08x}", magic));
        }
        let major_version = read_u16_le(&hdr_buf, 4);
        let minor_version = read_u16_le(&hdr_buf, 6);
        if major_version < 5 || major_version > 7 {
            return Err(format!("ZIM_UNSUPPORTED_MAJOR_VERSION: {}", major_version));
        }
        let mut uuid = [0u8; 16];
        uuid.copy_from_slice(&hdr_buf[8..24]);
        let entry_count = read_u32_le(&hdr_buf, 24);
        let cluster_count = read_u32_le(&hdr_buf, 28);
        let url_ptr_pos = read_u64_le(&hdr_buf, 32);
        let title_ptr_pos = read_u64_le(&hdr_buf, 40);
        let cluster_ptr_pos = read_u64_le(&hdr_buf, 48);
        let mime_list_pos = read_u64_le(&hdr_buf, 56);
        let main_page = read_u32_le(&hdr_buf, 64);
        let layout_page = read_u32_le(&hdr_buf, 68);
        let checksum_pos = read_u64_le(&hdr_buf, 72);

        if url_ptr_pos >= file_len || cluster_ptr_pos >= file_len || mime_list_pos >= file_len {
            return Err(String::from("ZIM_POINTER_TABLE_OUT_OF_BOUNDS"));
        }

        // Parse null-terminated MIME list (bounded to 8 KiB)
        let mime_read_len = ((file_len - mime_list_pos).min(8192)) as usize;
        let mut mime_raw = vec![0u8; mime_read_len];
        read_exact_at(&file, &mut mime_raw, mime_list_pos)?;
        let mut mime_types = Vec::new();
        let mut cur = 0usize;
        while cur < mime_raw.len() {
            if mime_raw[cur] == 0 {
                break;
            }
            let end = mime_raw[cur..]
                .iter()
                .position(|&b| b == 0)
                .map(|p| cur + p)
                .unwrap_or(mime_raw.len());
            mime_types.push(String::from_utf8_lossy(&mime_raw[cur..end]).into_owned());
            cur = end + 1;
            if mime_types.len() >= 1024 {
                break;
            }
        }

        Ok(Self {
            path: pb,
            file,
            file_len,
            header: ZimHeader {
                major_version,
                minor_version,
                uuid,
                entry_count,
                cluster_count,
                url_ptr_pos,
                title_ptr_pos,
                cluster_ptr_pos,
                mime_list_pos,
                main_page,
                layout_page,
                checksum_pos,
            },
            mime_types,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn file_len(&self) -> u64 {
        self.file_len
    }

    pub fn mime_name(&self, mime_id: u16) -> &str {
        self.mime_types
            .get(mime_id as usize)
            .map(|s| s.as_str())
            .unwrap_or("application/octet-stream")
    }

    pub fn read_url_ptr(&self, entry_idx: u32) -> Result<u64, String> {
        if entry_idx >= self.header.entry_count {
            return Err(format!(
                "ZIM_ENTRY_IDX_OOB: {} >= {}",
                entry_idx, self.header.entry_count
            ));
        }
        let mut buf = [0u8; 8];
        let pos = self.header.url_ptr_pos + (entry_idx as u64) * 8;
        read_exact_at(&self.file, &mut buf, pos)?;
        Ok(read_u64_le(&buf, 0))
    }

    pub fn read_cluster_bounds(&self, cluster_idx: u32) -> Result<(u64, u64), String> {
        if cluster_idx >= self.header.cluster_count {
            return Err(format!(
                "ZIM_CLUSTER_IDX_OOB: {} >= {}",
                cluster_idx, self.header.cluster_count
            ));
        }
        let pos = self.header.cluster_ptr_pos + (cluster_idx as u64) * 8;
        let mut buf = [0u8; 8];
        read_exact_at(&self.file, &mut buf, pos)?;
        let start = read_u64_le(&buf, 0);

        // Note: clusterPtrPos is sorted in most ZIMs, or bounded by next offset / checksum_pos.
        // If cluster_idx + 1 < cluster_count, read next cluster pointer; if non-monotonic (rare ZIM writer order),
        // scan cluster table for smallest offset > start, bounded by checksum_pos.
        let upper_cap = self.header.checksum_pos.min(self.file_len);
        let end = if cluster_idx + 1 < self.header.cluster_count {
            let mut next_buf = [0u8; 8];
            read_exact_at(&self.file, &mut next_buf, pos + 8)?;
            let next_off = read_u64_le(&next_buf, 0);
            if next_off > start && next_off <= upper_cap {
                next_off
            } else {
                self.find_next_cluster_offset_slow(start, upper_cap)?
            }
        } else {
            upper_cap
        };
        if end <= start {
            return Err(format!("ZIM_INVALID_CLUSTER_SPAN: {}..{}", start, end));
        }
        Ok((start, end))
    }

    fn find_next_cluster_offset_slow(&self, start: u64, upper_cap: u64) -> Result<u64, String> {
        let total = self.header.cluster_count as usize;
        let mut best = upper_cap;
        let chunk_elems = 4096usize;
        let mut raw = vec![0u8; chunk_elems * 8];
        let mut base = 0usize;
        while base < total {
            let cnt = (total - base).min(chunk_elems);
            let slice = &mut raw[..cnt * 8];
            let pos = self.header.cluster_ptr_pos + (base as u64) * 8;
            read_exact_at(&self.file, slice, pos)?;
            for i in 0..cnt {
                let v = read_u64_le(slice, i * 8);
                if v > start && v < best {
                    best = v;
                }
            }
            base += cnt;
        }
        Ok(best)
    }

    pub fn read_entry(&self, entry_idx: u32) -> Result<ZimDirEntry, String> {
        let offset = self.read_url_ptr(entry_idx)?;
        let max_read = ((self.file_len.saturating_sub(offset)).min(2048)) as usize;
        if max_read < 12 {
            return Err(format!("ZIM_SHORT_DIR_ENTRY_AT_{}", offset));
        }
        let mut buf = vec![0u8; max_read];
        read_exact_at(&self.file, &mut buf, offset)?;

        let mime_id = read_u16_le(&buf, 0);
        let _param_len = buf[2];
        let namespace = buf[3];
        let revision = read_u32_le(&buf, 4);

        let (payload, str_off) = if mime_id == ZIM_MIME_REDIRECT {
            let target_entry_idx = read_u32_le(&buf, 8);
            (ZimEntryPayload::Redirect { target_entry_idx }, 12usize)
        } else if mime_id == ZIM_MIME_LINK_TARGET || mime_id == ZIM_MIME_DELETED {
            (ZimEntryPayload::Special, 8usize)
        } else {
            if max_read < 16 {
                return Err(String::from("ZIM_SHORT_CONTENT_ENTRY"));
            }
            let cluster_idx = read_u32_le(&buf, 8);
            let blob_idx = read_u32_le(&buf, 12);
            (
                ZimEntryPayload::Content {
                    cluster_idx,
                    blob_idx,
                },
                16usize,
            )
        };

        let url_end = buf[str_off..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| str_off + p)
            .unwrap_or(buf.len());
        let url = String::from_utf8_lossy(&buf[str_off..url_end]).into_owned();
        let t_start = (url_end + 1).min(buf.len());
        let t_end = buf[t_start..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| t_start + p)
            .unwrap_or(buf.len());
        let raw_title = String::from_utf8_lossy(&buf[t_start..t_end]).into_owned();
        let title = if raw_title.is_empty() {
            url.clone()
        } else {
            raw_title
        };

        Ok(ZimDirEntry {
            entry_idx,
            mime_id,
            namespace,
            revision,
            url,
            title,
            payload,
        })
    }

    /// Exact `O(log2(entry_count))` binary search over `urlPtrPos` sorted by `(namespace, url)`
    /// with bounded redirect resolution (`<= 8` hops).
    pub fn lookup_by_namespace_and_url(
        &self,
        namespace: u8,
        target_url: &str,
    ) -> Result<Option<ZimDirEntry>, String> {
        assert!(self.header.entry_count <= u32::MAX);
        if self.header.entry_count == 0 {
            return Ok(None);
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = self.header.entry_count;
        let mut found_idx: Option<u32> = None;

        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let ent = self.read_entry(mid)?;
            let ord = ent
                .namespace
                .cmp(&namespace)
                .then_with(|| ent.url.as_bytes().cmp(target_url.as_bytes()));
            match ord {
                std::cmp::Ordering::Equal => {
                    found_idx = Some(mid);
                    break;
                }
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }

        let mut cur_idx = match found_idx {
            Some(i) => i,
            None => return Ok(None),
        };

        for _hop in 0..ZIM_MAX_REDIRECT_HOPS {
            let ent = self.read_entry(cur_idx)?;
            match ent.payload {
                ZimEntryPayload::Redirect { target_entry_idx } => {
                    cur_idx = target_entry_idx;
                }
                _ => return Ok(Some(ent)),
            }
        }
        Err(String::from("ZIM_REDIRECT_LOOP_EXCEEDED"))
    }

    /// Decompresses an entire ZIM cluster once and returns `(extended_offsets, raw_decompressed_bytes)`.
    pub fn decompress_cluster_raw(&self, cluster_idx: u32) -> Result<(bool, Vec<u8>), String> {
        let (start, end) = self.read_cluster_bounds(cluster_idx)?;
        let comp_len = (end - start) as usize;
        if comp_len == 0 || comp_len > ZIM_MAX_CLUSTER_RAW_BYTES {
            return Err(format!("ZIM_CLUSTER_SIZE_INVALID: {}", comp_len));
        }
        let mut comp_buf = vec![0u8; comp_len];
        read_exact_at(&self.file, &mut comp_buf, start)?;

        let cluster_info = comp_buf[0];
        let comp_type = cluster_info & 0x0F;
        let extended_offsets = (cluster_info & 0x10) != 0;
        let body = &comp_buf[1..];

        let raw = match comp_type {
            0 | 1 => body.to_vec(),
            4 => {
                let mut out = Vec::new();
                let mut reader = Cursor::new(body);
                lzma_rs::xz_decompress(&mut reader, &mut out)
                    .map_err(|e| format!("ZIM_XZ_DECOMPRESS_ERR(cluster={}): {}", cluster_idx, e))?;
                out
            }
            5 => {
                let mut decoder = ruzstd::StreamingDecoder::new(body)
                    .map_err(|e| format!("ZIM_ZSTD_INIT_ERR(cluster={}): {}", cluster_idx, e))?;
                let mut out = Vec::with_capacity(body.len() * 3);
                std::io::Read::read_to_end(&mut decoder, &mut out)
                    .map_err(|e| format!("ZIM_ZSTD_READ_ERR(cluster={}): {}", cluster_idx, e))?;
                out
            }
            other => {
                return Err(format!(
                    "ZIM_UNSUPPORTED_CLUSTER_COMP_TYPE(cluster={}): {}",
                    cluster_idx, other
                ))
            }
        };
        Ok((extended_offsets, raw))
    }

    /// Extracts all blobs from a decompressed cluster buffer in `O(num_blobs)` with zero copies.
    pub fn slice_all_cluster_blobs<'a>(
        extended_offsets: bool,
        raw: &'a [u8],
    ) -> Result<Vec<&'a [u8]>, String> {
        if extended_offsets {
            if raw.len() < 16 {
                return Ok(Vec::new());
            }
            let first_off = read_u64_le(raw, 0) as usize;
            if first_off < 16 || first_off > raw.len() || (first_off % 8) != 0 {
                return Err(format!("ZIM_BAD_EXT_BLOB_TABLE: first_off={}", first_off));
            }
            let n_offsets = first_off / 8;
            let n_blobs = n_offsets.saturating_sub(1);
            let mut out = Vec::with_capacity(n_blobs);
            for b in 0..n_blobs {
                let a = read_u64_le(raw, b * 8) as usize;
                let z = read_u64_le(raw, (b + 1) * 8) as usize;
                if a <= z && z <= raw.len() {
                    out.push(&raw[a..z]);
                } else {
                    return Err(format!("ZIM_EXT_BLOB_RANGE_ERR: {}..{}", a, z));
                }
            }
            Ok(out)
        } else {
            if raw.len() < 8 {
                return Ok(Vec::new());
            }
            let first_off = read_u32_le(raw, 0) as usize;
            if first_off < 8 || first_off > raw.len() || (first_off % 4) != 0 {
                return Err(format!("ZIM_BAD_U32_BLOB_TABLE: first_off={}", first_off));
            }
            let n_offsets = first_off / 4;
            let n_blobs = n_offsets.saturating_sub(1);
            let mut out = Vec::with_capacity(n_blobs);
            for b in 0..n_blobs {
                let a = read_u32_le(raw, b * 4) as usize;
                let z = read_u32_le(raw, (b + 1) * 4) as usize;
                if a <= z && z <= raw.len() {
                    out.push(&raw[a..z]);
                } else {
                    return Err(format!("ZIM_U32_BLOB_RANGE_ERR: {}..{}", a, z));
                }
            }
            Ok(out)
        }
    }

    pub fn read_blob(&self, cluster_idx: u32, blob_idx: u32) -> Result<Vec<u8>, String> {
        let (ext, raw) = self.decompress_cluster_raw(cluster_idx)?;
        let blobs = Self::slice_all_cluster_blobs(ext, &raw)?;
        let slice = blobs
            .get(blob_idx as usize)
            .ok_or_else(|| format!("ZIM_BLOB_IDX_OOB: {} >= {}", blob_idx, blobs.len()))?;
        Ok(slice.to_vec())
    }
}

/// Converts raw ZIM HTML bytes into clean, compact Markdown/code text suitable for
/// Stage C pretraining shards and `<|vault_ctx|>` retrieval blocks.
pub fn html_to_clean_markdown(html_bytes: &[u8], max_chars: usize) -> String {
    assert!(max_chars > 0);
    let src = String::from_utf8_lossy(html_bytes);
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len.min(max_chars).min(65536));

    let mut i = 0usize;
    let mut skip_depth_script_style = 0usize;
    let mut in_pre = false;
    let mut last_was_space = true;
    let mut consec_newlines = 0usize;

    while i < len && out.len() < max_chars {
        let b = bytes[i];
        if b == b'<' {
            let tag_end = match bytes[i..].iter().position(|&c| c == b'>') {
                Some(p) => i + p,
                None => break,
            };
            let tag_raw = &src[i + 1..tag_end];
            let tag_trim = tag_raw.trim();
            let is_close = tag_trim.starts_with('/');
            let name_slice = if is_close {
                tag_trim[1..].trim_start()
            } else {
                tag_trim
            };
            let tag_name_end = name_slice
                .find(|c: char| c.is_ascii_whitespace() || c == '/')
                .unwrap_or(name_slice.len());
            let tag_lower = name_slice[..tag_name_end].to_ascii_lowercase();
            let self_closing = tag_trim.ends_with('/');

            if tag_lower == "script"
                || tag_lower == "style"
                || tag_lower == "svg"
                || tag_lower == "nav"
                || tag_lower == "footer"
            {
                if is_close {
                    skip_depth_script_style = skip_depth_script_style.saturating_sub(1);
                } else if !self_closing {
                    skip_depth_script_style += 1;
                }
            } else if skip_depth_script_style == 0 {
                match tag_lower.as_str() {
                    "h1" if !is_close => {
                        push_newline(&mut out, &mut consec_newlines, &mut last_was_space);
                        out.push_str("# ");
                        last_was_space = true;
                    }
                    "h2" if !is_close => {
                        push_newline(&mut out, &mut consec_newlines, &mut last_was_space);
                        out.push_str("## ");
                        last_was_space = true;
                    }
                    "h3" | "h4" if !is_close => {
                        push_newline(&mut out, &mut consec_newlines, &mut last_was_space);
                        out.push_str("### ");
                        last_was_space = true;
                    }
                    "h1" | "h2" | "h3" | "h4" | "p" | "div" | "tr" | "br" | "section"
                    | "article" => {
                        push_newline(&mut out, &mut consec_newlines, &mut last_was_space);
                    }
                    "li" if !is_close => {
                        push_newline(&mut out, &mut consec_newlines, &mut last_was_space);
                        out.push_str("- ");
                        last_was_space = true;
                    }
                    "pre" => {
                        push_newline(&mut out, &mut consec_newlines, &mut last_was_space);
                        out.push_str("```\n");
                        in_pre = !is_close;
                        last_was_space = true;
                        consec_newlines = 1;
                    }
                    "code" if !in_pre => {
                        out.push('`');
                        last_was_space = false;
                    }
                    "td" | "th" if is_close => {
                        out.push_str(" | ");
                        last_was_space = true;
                    }
                    _ => {}
                }
            }
            i = tag_end + 1;
            continue;
        }

        if skip_depth_script_style > 0 {
            i += 1;
            continue;
        }

        if b == b'&' {
            if let Some(semi_rel) = bytes[i.. (i + 16).min(len)].iter().position(|&c| c == b';') {
                let ent = &src[i + 1..i + semi_rel];
                let decoded = match ent {
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "amp" => Some('&'),
                    "quot" => Some('"'),
                    "apos" | "#39" | "#x27" => Some('\''),
                    "nbsp" | "#160" => Some(' '),
                    _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                        u32::from_str_radix(&ent[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    _ if ent.starts_with('#') => {
                        ent[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(ch) = decoded {
                    append_clean_char(&mut out, ch, in_pre, &mut last_was_space, &mut consec_newlines);
                    i += semi_rel + 1;
                    continue;
                }
            }
        }

        let ch = src[i..].chars().next().unwrap_or(' ');
        append_clean_char(&mut out, ch, in_pre, &mut last_was_space, &mut consec_newlines);
        i += ch.len_utf8();
    }

    out.trim().to_string()
}

fn push_newline(out: &mut String, consec_newlines: &mut usize, last_was_space: &mut bool) {
    if !out.is_empty() && *consec_newlines < 2 {
        out.push('\n');
        *consec_newlines += 1;
        *last_was_space = true;
    }
}

fn append_clean_char(
    out: &mut String,
    ch: char,
    in_pre: bool,
    last_was_space: &mut bool,
    consec_newlines: &mut usize,
) {
    if in_pre {
        if ch != '\r' {
            out.push(ch);
            if ch == '\n' {
                *consec_newlines += 1;
            } else {
                *consec_newlines = 0;
            }
        }
    } else if ch == '\n' || ch == '\r' || ch == ' ' || ch == '\t' {
        if !*last_was_space && !out.is_empty() {
            out.push(' ');
            *last_was_space = true;
        }
    } else {
        out.push(ch);
        *last_was_space = false;
        *consec_newlines = 0;
    }
}

fn is_common_stopword(low: &str) -> bool {
    matches!(
        low,
        "the" | "of" | "and" | "in" | "to" | "is" | "for" | "with" | "on" | "as"
            | "by" | "at" | "an" | "be" | "or" | "it" | "are" | "from" | "that"
            | "this" | "was" | "were" | "can" | "not" | "has" | "have" | "which"
            | "also" | "into" | "such" | "than" | "its" | "may" | "used" | "using"
    )
}

/// Deterministic signed feature-hashing encoder mapping `(title, body)` into a
/// L2-normalized `128D` INT8 `SH4Z` vector (`[-127, 127]`) for `KuroANN` IVF search.
pub fn encode_text_to_sh4z_128d_i8(title: &str, body: &str) -> [i8; 128] {
    assert!(title.len() <= 16_777_216);
    let mut accum = [0i32; 128];

    let mut feed_token = |tok: &[u8], weight: i32| {
        if tok.is_empty() {
            return;
        }
        let h = fnv1a_64(tok);
        let d0 = (h & 127) as usize;
        let s0 = if ((h >> 7) & 1) == 0 { weight } else { -weight };
        let d1 = ((h >> 16) & 127) as usize;
        let s1 = if ((h >> 23) & 1) == 0 { weight } else { -weight };
        accum[d0] = accum[d0].saturating_add(s0);
        accum[d1] = accum[d1].saturating_add(s1);
    };

    // Title tokens receive 5x salience weight so title/symbol queries lock immediately
    for raw_w in title.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if raw_w.len() >= 2 {
            let low = raw_w.to_ascii_lowercase();
            if !is_common_stopword(&low) {
                feed_token(low.as_bytes(), 5);
            }
        }
    }
    // Cap per-document body term frequency via sublinear first-2048-char scan without stopwords
    let body_cap = &body[..body.floor_char_boundary(body.len().min(2048))];
    for raw_w in body_cap.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if raw_w.len() >= 2 {
            let low = raw_w.to_ascii_lowercase();
            if !is_common_stopword(&low) {
                feed_token(low.as_bytes(), 1);
            }
        }
    }

    let mut norm_sq: f64 = 0.0;
    for &v in &accum {
        norm_sq += (v as f64) * (v as f64);
    }
    let mut out = [0i8; 128];
    if norm_sq <= 1e-9 {
        return out;
    }
    // True L2 unit-sphere quantization (target ||q||_2 ~= 360 across all document lengths)
    let l2_scale = 360.0 / norm_sq.sqrt();
    for i in 0..128 {
        let q = ((accum[i] as f64) * l2_scale).round().clamp(-127.0, 127.0) as i8;
        out[i] = q;
    }
    out
}

/// Parallel cluster-first harvester that decompresses each ZIM cluster at most once
/// across Rayon threads and extracts clean Markdown documents (`>= min_chars`).
pub fn harvest_zim_clean_articles_parallel(
    archive: &ZimArchive,
    max_clusters: usize,
    min_chars: usize,
    max_chars_per_doc: usize,
) -> Vec<String> {
    assert!(min_chars > 0);
    assert!(max_chars_per_doc >= min_chars);
    let n_cl = (archive.header.cluster_count as usize).min(max_clusters);
    (0..n_cl)
        .into_par_iter()
        .flat_map_iter(|c_idx| {
            let mut docs = Vec::new();
            if let Ok((ext, raw)) = archive.decompress_cluster_raw(c_idx as u32) {
                if let Ok(blobs) = ZimArchive::slice_all_cluster_blobs(ext, &raw) {
                    for blob in blobs {
                        // Fast HTML heuristic filter (skip binary PNG/JPEG/CSS/JS blobs)
                        if blob.len() >= min_chars
                            && !blob.starts_with(b"\x89PNG")
                            && !blob.starts_with(b"\xFF\xD8\xFF")
                            && !blob.starts_with(b"RIFF")
                            && (blob.windows(5).take(256).any(|w| {
                                w.eq_ignore_ascii_case(b"<html")
                                    || w.eq_ignore_ascii_case(b"<!doc")
                                    || w.eq_ignore_ascii_case(b"<h1")
                                    || w.eq_ignore_ascii_case(b"<div")
                                    || w.eq_ignore_ascii_case(b"<p>")
                            }))
                        {
                            let md = html_to_clean_markdown(blob, max_chars_per_doc);
                            if md.len() >= min_chars {
                                docs.push(md);
                            }
                        }
                    }
                }
            }
            docs
        })
        .collect()
}

/// Top-K semantic search over an indexed `OpenZIM` catalog using `sh4z_nvme_ann::search_sh4z_128d_top10`.
pub fn search_zim_kuroann_top_k(
    query: &str,
    index_vecs: &[([i8; 128], bool)],
    records: &[ZimKuroAnnRecord],
    k: usize,
) -> Vec<ZimKuroAnnRecord> {
    assert_eq!(index_vecs.len(), records.len());
    if records.is_empty() || k == 0 {
        return Vec::new();
    }
    let q_vec = encode_text_to_sh4z_128d_i8(query, query);
    let (top10_ids, _evaluated) =
        sh4z_nvme_ann::search_sh4z_128d_top10(&q_vec, index_vecs, index_vecs.len());
    let mut hits = Vec::with_capacity(k.min(10));
    for &idx in top10_ids.iter().take(k.min(10)) {
        if idx < records.len() {
            hits.push(records[idx]);
        }
    }
    hits
}

pub const OZIX_MAGIC: u32 = 0x5849_5A4F; // "OZIX"
pub const OZIX_VERSION: u32 = 7500;

#[derive(Clone, Debug)]
pub struct ZimVaultHit {
    pub zim_name: String,
    pub record: ZimKuroAnnRecord,
    pub snippet_markdown: String,
}

pub struct ZimVaultCatalog {
    pub zim_paths: Vec<PathBuf>,
    pub domain_ids: Vec<u16>,
    pub vecs: Vec<([i8; 128], bool)>,
    pub records: Vec<ZimKuroAnnRecord>,
}

impl ZimVaultCatalog {
    /// Builds a unified `KuroANN` `128D` INT8 `SH4Z` index across multiple `.zim` files
    /// by scanning up to `max_entries_per_zim` content directory entries and sampling
    /// cluster blobs sequentially.
    pub fn build_from_zim_files(
        sources: &[(PathBuf, u16)],
        max_entries_per_zim: usize,
    ) -> Result<Self, String> {
        assert!(sources.len() <= 255);
        assert!(max_entries_per_zim > 0);
        let mut zim_paths = Vec::with_capacity(sources.len());
        let mut domain_ids = Vec::with_capacity(sources.len());
        let mut vecs = Vec::new();
        let mut records = Vec::new();

        for (zim_id_usize, (p, dom_id)) in sources.iter().enumerate() {
            let zim_id = zim_id_usize as u8;
            zim_paths.push(p.clone());
            domain_ids.push(*dom_id);
            if !p.exists() {
                continue;
            }
            let arch = ZimArchive::open(p)?;
            let total_e = arch.header.entry_count as usize;
            let stride = (total_e / max_entries_per_zim.max(1)).max(1);

            // Group sampled content entries by cluster_idx so each touched cluster decompresses once!
            let mut sampled_entries: Vec<ZimDirEntry> = Vec::new();
            let mut e_idx = 0usize;
            while e_idx < total_e && sampled_entries.len() < max_entries_per_zim {
                if let Ok(ent) = arch.read_entry(e_idx as u32) {
                    if let ZimEntryPayload::Content { .. } = ent.payload {
                        let m_name = arch.mime_name(ent.mime_id);
                        if m_name.contains("html") || m_name.starts_with("text/plain") {
                            sampled_entries.push(ent);
                        }
                    }
                }
                e_idx += stride;
            }

            sampled_entries.sort_by_key(|e| match e.payload {
                ZimEntryPayload::Content { cluster_idx, blob_idx } => (cluster_idx, blob_idx),
                _ => (u32::MAX, u32::MAX),
            });

            let mut cached_cluster: Option<(u32, bool, Vec<u8>)> = None;
            for ent in sampled_entries {
                if let ZimEntryPayload::Content {
                    cluster_idx,
                    blob_idx,
                } = ent.payload
                {
                    let need_load = match cached_cluster {
                        Some((cid, _, _)) => cid != cluster_idx,
                        None => true,
                    };
                    if need_load {
                        cached_cluster = arch
                            .decompress_cluster_raw(cluster_idx)
                            .ok()
                            .map(|(ext, raw)| (cluster_idx, ext, raw));
                    }
                    if let Some((_, ext, ref raw)) = cached_cluster {
                        if let Ok(blobs) = ZimArchive::slice_all_cluster_blobs(ext, raw) {
                            if let Some(&blob) = blobs.get(blob_idx as usize) {
                                let clean = html_to_clean_markdown(blob, 1536);
                                if clean.len() >= 48 {
                                    let v128 = encode_text_to_sh4z_128d_i8(&ent.title, &clean);
                                    let rec = ZimKuroAnnRecord {
                                        url_fnv64: fnv1a_64(ent.url.as_bytes()),
                                        entry_idx: ent.entry_idx,
                                        cluster_idx,
                                        blob_idx,
                                        clean_len: clean.len() as u32,
                                        title_fnv32: fnv1a_32(ent.title.as_bytes()),
                                        domain_id: *dom_id,
                                        zim_id,
                                        mime_kind: 1,
                                    };
                                    vecs.push((v128, false));
                                    records.push(rec);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            zim_paths,
            domain_ids,
            vecs,
            records,
        })
    }

    pub fn save_ozix<P: AsRef<Path>>(&self, dst: P) -> Result<usize, String> {
        use std::io::Write;
        assert_eq!(self.vecs.len(), self.records.len());
        let mut out = Vec::with_capacity(64 + self.records.len() * 160);
        out.extend_from_slice(&OZIX_MAGIC.to_le_bytes());
        out.extend_from_slice(&OZIX_VERSION.to_le_bytes());
        out.extend_from_slice(&(self.zim_paths.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.records.len() as u32).to_le_bytes());
        for (p, &dom) in self.zim_paths.iter().zip(self.domain_ids.iter()) {
            let s = p.to_string_lossy();
            let sb = s.as_bytes();
            out.extend_from_slice(&(sb.len() as u16).to_le_bytes());
            out.extend_from_slice(&dom.to_le_bytes());
            out.extend_from_slice(sb);
        }
        for (rec, (vec128, _)) in self.records.iter().zip(self.vecs.iter()) {
            out.extend_from_slice(&rec.url_fnv64.to_le_bytes());
            out.extend_from_slice(&rec.entry_idx.to_le_bytes());
            out.extend_from_slice(&rec.cluster_idx.to_le_bytes());
            out.extend_from_slice(&rec.blob_idx.to_le_bytes());
            out.extend_from_slice(&rec.clean_len.to_le_bytes());
            out.extend_from_slice(&rec.title_fnv32.to_le_bytes());
            out.extend_from_slice(&rec.domain_id.to_le_bytes());
            out.push(rec.zim_id);
            out.push(rec.mime_kind);
            for &vi in vec128.iter() {
                out.push(vi as u8);
            }
        }
        let mut f = File::create(dst.as_ref())
            .map_err(|e| format!("OZIX_CREATE_ERR({}): {}", dst.as_ref().display(), e))?;
        f.write_all(&out)
            .map_err(|e| format!("OZIX_WRITE_ERR: {}", e))?;
        Ok(out.len())
    }

    pub fn load_ozix<P: AsRef<Path>>(src: P) -> Result<Self, String> {
        let raw = std::fs::read(src.as_ref())
            .map_err(|e| format!("OZIX_READ_ERR({}): {}", src.as_ref().display(), e))?;
        if raw.len() < 16 {
            return Err(String::from("OZIX_TOO_SHORT"));
        }
        if read_u32_le(&raw, 0) != OZIX_MAGIC || read_u32_le(&raw, 4) != OZIX_VERSION {
            return Err(String::from("OZIX_BAD_HEADER"));
        }
        let n_paths = read_u32_le(&raw, 8) as usize;
        let n_recs = read_u32_le(&raw, 12) as usize;
        let mut cur = 16usize;
        let mut zim_paths = Vec::with_capacity(n_paths);
        let mut domain_ids = Vec::with_capacity(n_paths);
        for _ in 0..n_paths {
            if cur + 4 > raw.len() {
                return Err(String::from("OZIX_TRUNCATED_PATH_HDR"));
            }
            let plen = read_u16_le(&raw, cur) as usize;
            let dom = read_u16_le(&raw, cur + 2);
            cur += 4;
            if cur + plen > raw.len() {
                return Err(String::from("OZIX_TRUNCATED_PATH_STR"));
            }
            let ps = String::from_utf8_lossy(&raw[cur..cur + plen]).into_owned();
            zim_paths.push(PathBuf::from(ps));
            domain_ids.push(dom);
            cur += plen;
        }
        if cur + n_recs * 160 > raw.len() {
            return Err(String::from("OZIX_TRUNCATED_RECORDS"));
        }
        let mut vecs = Vec::with_capacity(n_recs);
        let mut records = Vec::with_capacity(n_recs);
        for _ in 0..n_recs {
            let rec = ZimKuroAnnRecord {
                url_fnv64: read_u64_le(&raw, cur),
                entry_idx: read_u32_le(&raw, cur + 8),
                cluster_idx: read_u32_le(&raw, cur + 12),
                blob_idx: read_u32_le(&raw, cur + 16),
                clean_len: read_u32_le(&raw, cur + 20),
                title_fnv32: read_u32_le(&raw, cur + 24),
                domain_id: read_u16_le(&raw, cur + 28),
                zim_id: raw[cur + 30],
                mime_kind: raw[cur + 31],
            };
            let mut v128 = [0i8; 128];
            for d in 0..128 {
                v128[d] = raw[cur + 32 + d] as i8;
            }
            records.push(rec);
            vecs.push((v128, false));
            cur += 160;
        }
        Ok(Self {
            zim_paths,
            domain_ids,
            vecs,
            records,
        })
    }

    /// Queries the `KuroANN` index (Top-10 `128D` INT8 `SH4Z` candidates + lexical token
    /// rerank) and decompresses ONLY the winning ZIM clusters to materialize `<|vault_ctx|>`.
    pub fn query_with_snippets(
        &self,
        query: &str,
        top_k: usize,
        max_chars_per_hit: usize,
    ) -> Vec<ZimVaultHit> {
        if top_k == 0 {
            return Vec::new();
        }
        let cand_k = top_k.max(10);
        let hits = search_zim_kuroann_top_k(query, &self.vecs, &self.records, cand_k);
        let q_terms: Vec<String> = query
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|w| w.len() >= 2)
            .map(|w| w.to_ascii_lowercase())
            .filter(|w| !is_common_stopword(w))
            .collect();
        let mut scored: Vec<(i64, ZimVaultHit)> = Vec::with_capacity(hits.len());
        for (rank_idx, rec) in hits.into_iter().enumerate() {
            if let Some(p) = self.zim_paths.get(rec.zim_id as usize) {
                if let Ok(arch) = ZimArchive::open(p) {
                    if let Ok(blob) = arch.read_blob(rec.cluster_idx, rec.blob_idx) {
                        let md = html_to_clean_markdown(&blob, max_chars_per_hit.max(512));
                        let zname = p
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|| String::from("unknown.zim"));
                        let md_low = md.to_ascii_lowercase();
                        let zn_low = zname.to_ascii_lowercase();
                        let mut lex_score: i64 = (20usize.saturating_sub(rank_idx)) as i64;
                        for qt in &q_terms {
                            if zn_low.contains(qt.as_str()) {
                                lex_score += 25;
                            }
                            if md_low.contains(qt.as_str()) {
                                lex_score += 15;
                            }
                        }
                        let trimmed_md = if md.len() > max_chars_per_hit {
                            md[..md.floor_char_boundary(max_chars_per_hit)].to_string()
                        } else {
                            md
                        };
                        scored.push((
                            lex_score,
                            ZimVaultHit {
                                zim_name: zname,
                                record: rec,
                                snippet_markdown: trimmed_md,
                            },
                        ));
                    }
                }
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().take(top_k).map(|(_, h)| h).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_cleaner_and_sh4z_128d_retrieval() {
        let html = b"<html><head><style>.x{color:red}</style></head><body><h1>Vec::with_capacity</h1><p>Constructs a new, empty <code>Vec&lt;T&gt;</code> with the specified capacity.</p><pre>let mut v = Vec::with_capacity(10);</pre></body></html>";
        let md = html_to_clean_markdown(html, 4096);
        assert!(md.contains("# Vec::with_capacity"));
        assert!(md.contains("`Vec<T>`"));
        assert!(md.contains("let mut v = Vec::with_capacity(10);"));
        assert!(!md.contains("color:red"));

        let v_rust = encode_text_to_sh4z_128d_i8(
            "Vec::with_capacity",
            "Constructs an empty Rust vector with preallocated heap capacity without reallocating",
        );
        let v_sql = encode_text_to_sh4z_128d_i8(
            "CREATE INDEX sqlite",
            "B-tree index on relational database table columns for SELECT WHERE queries",
        );
        let vecs = vec![(v_rust, false), (v_sql, false)];
        let recs = vec![
            ZimKuroAnnRecord {
                zim_id: 1,
                mime_kind: 1,
                domain_id: 10,
                entry_idx: 1,
                cluster_idx: 0,
                blob_idx: 0,
                clean_len: 120,
                url_fnv64: 111,
                title_fnv32: 11,
            },
            ZimKuroAnnRecord {
                zim_id: 2,
                mime_kind: 1,
                domain_id: 20,
                entry_idx: 2,
                cluster_idx: 0,
                blob_idx: 1,
                clean_len: 120,
                url_fnv64: 222,
                title_fnv32: 22,
            },
        ];
        let top = search_zim_kuroann_top_k("Rust Vec preallocated capacity", &vecs, &recs, 1);
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].zim_id, 1);
    }

    #[test]
    fn test_live_devdocs_rust_zim_if_present() {
        let p = Path::new(
            "E:\\Sovereign_Manifold_SSD_Vault\\planetary_zim_hot\\devdocs\\devdocs_en_rust_2026-10.zim",
        );
        if !p.exists() {
            return;
        }
        let zim = ZimArchive::open(p).expect("open real devdocs_en_rust_2026-10.zim");
        assert!(zim.header.entry_count > 100);
        assert!(zim.header.cluster_count > 0);
        assert!(!zim.mime_types.is_empty());

        let docs = harvest_zim_clean_articles_parallel(&zim, 4, 80, 4096);
        assert!(
            !docs.is_empty(),
            "Should extract real clean Rust docs from ZIM clusters"
        );

        let sql_p = PathBuf::from(
            "E:\\Sovereign_Manifold_SSD_Vault\\planetary_zim_hot\\devdocs\\devdocs_en_sqlite_2026-10.zim",
        );
        let cat = ZimVaultCatalog::build_from_zim_files(
            &[(p.to_path_buf(), 1), (sql_p, 2)],
            64,
        )
        .expect("build multi-ZIM KuroANN catalog");
        assert!(!cat.records.is_empty());

        let ozix_tmp = PathBuf::from(
            "E:\\Sovereign_Manifold_SSD_Vault\\planetary_zim_hot\\test_roundtrip_v7500.ozix",
        );
        let written = cat.save_ozix(&ozix_tmp).expect("save ozix");
        assert!(written > 160);
        let loaded = ZimVaultCatalog::load_ozix(&ozix_tmp).expect("load ozix");
        assert_eq!(loaded.records.len(), cat.records.len());
        let hits = loaded.query_with_snippets("SELECT TABLE SQLite query", 2, 512);
        assert!(!hits.is_empty() && !hits[0].snippet_markdown.is_empty());
        let _ = std::fs::remove_file(&ozix_tmp);
    }
}
