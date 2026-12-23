use std::collections::HashMap;
use anyhow::Result;
use reqwest::Client;

use crate::models::{ExifData, ImageOsintResult};

pub async fn analyze_image(
    params: &serde_json::Value,
    client: &Client,
) -> Result<ImageOsintResult> {
    let mode = params["mode"].as_str().unwrap_or("url");
    let image_url = params["image_url"].as_str().unwrap_or("").to_string();

    let mut result = ImageOsintResult {
        image_url: image_url.clone(),
        mode: mode.to_string(),
        exif: None,
        search_urls: build_search_urls(&image_url),
        saucenao_results: vec![],
    };

    if mode == "url" && !image_url.is_empty() {
        // Try to fetch and extract EXIF
        if let Ok(resp) = client.get(&image_url).send().await {
            if let Ok(bytes) = resp.bytes().await {
                result.exif = extract_exif_from_bytes(&bytes);
            }
        }
    } else if mode == "upload" {
        if let Some(b64) = params["image_data"].as_str() {
            if let Ok(bytes) = base64_decode(b64) {
                result.exif = extract_exif_from_bytes(&bytes);
            }
        }
    } else if mode == "hash" {
        let h = params["hash"].as_str().unwrap_or("").to_string();
        result.search_urls = HashMap::from([
            ("TinEye".to_string(), format!("https://www.tineye.com/search/?url=&hash={}", h)),
            ("SauceNAO".to_string(), format!("https://saucenao.com/search.php?hash={}", h)),
        ]);
    }

    Ok(result)
}

fn build_search_urls(image_url: &str) -> HashMap<String, String> {
    if image_url.is_empty() {
        return HashMap::new();
    }
    let enc = urlencoding::encode(image_url).to_string();
    HashMap::from([
        ("TinEye".to_string(), format!("https://www.tineye.com/search/?url={}", enc)),
        ("Google Lens".to_string(), format!("https://lens.google.com/uploadbyurl?url={}", enc)),
        ("Yandex Images".to_string(), format!("https://yandex.com/images/search?url={}&rpt=imageview", enc)),
        ("Bing Visual Search".to_string(), format!("https://www.bing.com/images/search?view=detailv2&iss=sbi&q=imgurl:{}", enc)),
        ("SauceNAO".to_string(), format!("https://saucenao.com/search.php?url={}", enc)),
        ("IQDB".to_string(), format!("https://iqdb.org/?url={}", enc)),
    ])
}

fn extract_exif_from_bytes(bytes: &[u8]) -> Option<ExifData> {
    let mut exif = ExifData::default();

    // Hashes
    exif.md5 = Some(format!("{:x}", md5::compute(bytes)));
    use sha2::{Sha256, Digest};
    exif.sha256 = Some(format!("{:x}", Sha256::digest(bytes)));
    exif.file_size = Some(bytes.len() as u64);

    // JPEG/PNG format detection
    if bytes.starts_with(b"\xff\xd8\xff") {
        exif.format = Some("JPEG".to_string());
        parse_jpeg_exif(bytes, &mut exif);
    } else if bytes.starts_with(b"\x89PNG") {
        exif.format = Some("PNG".to_string());
        parse_png_dimensions(bytes, &mut exif);
    } else if bytes.starts_with(b"GIF8") {
        exif.format = Some("GIF".to_string());
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        exif.format = Some("WEBP".to_string());
    }

    Some(exif)
}

fn parse_png_dimensions(data: &[u8], exif: &mut ExifData) {
    if data.len() >= 24 {
        let w = u32::from_be_bytes(data[16..20].try_into().unwrap_or([0;4]));
        let h = u32::from_be_bytes(data[20..24].try_into().unwrap_or([0;4]));
        if w > 0 && h > 0 {
            exif.dimensions = Some(format!("{}x{}", w, h));
        }
    }
}

fn parse_jpeg_exif(data: &[u8], exif: &mut ExifData) {
    // Find SOF marker (0xFFC0) for dimensions
    let mut i = 2usize;
    while i + 3 < data.len() {
        if data[i] != 0xFF { break; }
        let marker = data[i + 1];
        if i + 3 >= data.len() { break; }
        let seg_len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;

        if marker == 0xC0 || marker == 0xC2 {
            if i + 9 < data.len() {
                let h = u16::from_be_bytes([data[i+5], data[i+6]]);
                let w = u16::from_be_bytes([data[i+7], data[i+8]]);
                exif.dimensions = Some(format!("{}x{}", w, h));
            }
        } else if marker == 0xE1 && seg_len > 6 {
            // APP1 — might be EXIF
            let app1 = &data[i+4..std::cmp::min(i+4+seg_len, data.len())];
            if app1.starts_with(b"Exif\0\0") {
                parse_exif_tiff(&app1[6..], exif);
            }
        }
        if seg_len < 2 { break; }
        i += 2 + seg_len;
    }
}

fn parse_exif_tiff(data: &[u8], exif: &mut ExifData) {
    if data.len() < 8 { return; }
    let le = &data[0..2] == b"II";
    let read_u16 = |off: usize| -> u16 {
        if off + 1 >= data.len() { return 0; }
        if le { u16::from_le_bytes([data[off], data[off+1]]) }
        else   { u16::from_be_bytes([data[off], data[off+1]]) }
    };
    let read_u32 = |off: usize| -> u32 {
        if off + 3 >= data.len() { return 0; }
        if le { u32::from_le_bytes(data[off..off+4].try_into().unwrap_or([0;4])) }
        else   { u32::from_be_bytes(data[off..off+4].try_into().unwrap_or([0;4])) }
    };

    let ifd0_off = read_u32(4) as usize;
    if ifd0_off + 2 >= data.len() { return; }
    let count = read_u16(ifd0_off) as usize;

    for i in 0..count {
        let entry_off = ifd0_off + 2 + i * 12;
        if entry_off + 11 >= data.len() { break; }
        let tag = read_u16(entry_off);
        let type_ = read_u16(entry_off + 2);
        let value_off = read_u32(entry_off + 8) as usize;

        let read_ascii = |voff: usize, count: usize| -> String {
            let end = std::cmp::min(voff + count, data.len());
            String::from_utf8_lossy(&data[voff..end])
                .trim_matches('\0').trim().to_string()
        };

        match tag {
            0x010F => { // Make
                exif.make = Some(read_ascii(value_off, 32)).filter(|s| !s.is_empty());
            }
            0x0110 => { // Model
                exif.model = Some(read_ascii(value_off, 32)).filter(|s| !s.is_empty());
            }
            0x0131 => { // Software
                exif.software = Some(read_ascii(value_off, 64)).filter(|s| !s.is_empty());
            }
            0x9003 | 0x0132 => { // DateTimeOriginal / DateTime
                exif.datetime = Some(read_ascii(value_off, 20)).filter(|s| !s.is_empty());
            }
            _ => {}
        }
    }
}

fn base64_decode(s: &str) -> Result<Vec<u8>> {
    use std::io::Read;
    // Simple base64 decode
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let padding = (4 - clean.len() % 4) % 4;
    let padded = clean + &"=".repeat(padding);
    // Use std only — no dep
    let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = Vec::new();
    let chars: Vec<char> = padded.chars().collect();
    for chunk in chars.chunks(4) {
        let values: Vec<u8> = chunk.iter()
            .map(|&c| alphabet.find(c).unwrap_or(0) as u8)
            .collect();
        if values.len() < 4 { break; }
        result.push((values[0] << 2) | (values[1] >> 4));
        if chunk[2] != '=' { result.push((values[1] << 4) | (values[2] >> 2)); }
        if chunk[3] != '=' { result.push((values[2] << 6) | values[3]); }
    }
    Ok(result)
}
