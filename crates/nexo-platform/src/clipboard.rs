use std::{borrow::Cow, io, sync::Mutex};

use arboard::ImageData;
use nexo_core::{ClipContent, ClipRead, Clipboard};

pub struct SystemClipboard {
    board: Mutex<arboard::Clipboard>,
    /// Última imagen codificada: comprimir a PNG es caro y suele repetirse.
    image: Mutex<Option<([u8; 32], ClipContent)>>,
}

impl SystemClipboard {
    pub fn new() -> Result<Self, arboard::Error> {
        Ok(Self { board: Mutex::new(arboard::Clipboard::new()?), image: Mutex::new(None) })
    }

    fn encode(&self, img: ImageData<'_>) -> Option<ClipContent> {
        let (width, height) = (img.width as u32, img.height as u32);
        let key = *blake3::Hasher::new().update(&width.to_le_bytes()).update(&img.bytes).finalize().as_bytes();
        let mut cache = self.image.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((k, content)) = &*cache {
            if *k == key {
                return Some(content.clone());
            }
        }
        let mut png = Vec::new();
        let mut enc = png::Encoder::new(&mut png, width, height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        enc.write_header().ok()?.write_image_data(&img.bytes).ok()?;
        let content = ClipContent::Image { width, height, png };
        *cache = Some((key, content.clone()));
        Some(content)
    }
}

impl Clipboard for SystemClipboard {
    fn change_count(&self) -> Option<u64> {
        #[cfg(target_os = "macos")]
        return Some(crate::macos::change_count());
        #[cfg(windows)]
        return crate::windows::change_count();
        #[cfg(target_os = "linux")]
        None
    }

    fn read(&self) -> ClipRead {
        #[cfg(target_os = "macos")]
        if crate::macos::is_concealed() {
            return ClipRead::Concealed;
        }
        #[cfg(windows)]
        if crate::windows::is_concealed() {
            return ClipRead::Concealed;
        }
        let mut board = self.board.lock().unwrap_or_else(|e| e.into_inner());
        // Al copiar un archivo, el sistema añade su nombre como texto: no es una copia de texto.
        if board.get().file_list().is_ok_and(|f| !f.is_empty()) {
            return ClipRead::Empty;
        }
        if let Ok(text) = board.get_text() {
            if !text.is_empty() {
                return ClipRead::Content(ClipContent::text(text));
            }
        }
        match board.get_image().ok().and_then(|img| self.encode(img)) {
            Some(content) => ClipRead::Content(content),
            None => ClipRead::Empty,
        }
    }

    fn write(&self, content: &ClipContent) -> io::Result<()> {
        let mut board = self.board.lock().unwrap_or_else(|e| e.into_inner());
        match content {
            ClipContent::Text { text } => board.set_text(text.as_str()),
            ClipContent::Image { png, .. } => board.set_image(decode(png)?),
        }
        .map_err(io::Error::other)
    }
}

/// Decodifica una imagen recibida con un límite contra «bombas» PNG.
fn decode(data: &[u8]) -> io::Result<ImageData<'static>> {
    const MAX_BYTES: usize = 256 << 20;
    let limits = png::Limits { bytes: MAX_BYTES };
    let mut dec = png::Decoder::new_with_limits(io::Cursor::new(data), limits);
    dec.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = dec.read_info().map_err(io::Error::other)?;
    let size = reader.output_buffer_size().filter(|s| *s <= MAX_BYTES);
    let mut buf = vec![0; size.ok_or_else(|| io::Error::other("imagen demasiado grande"))?];
    let info = reader.next_frame(&mut buf).map_err(io::Error::other)?;
    buf.truncate(info.buffer_size());
    let bytes = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::GrayscaleAlpha => buf.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        other => return Err(io::Error::other(format!("formato {other:?}"))),
    };
    Ok(ImageData { width: info.width as usize, height: info.height as usize, bytes: Cow::Owned(bytes) })
}

#[cfg(test)]
#[test]
fn images_survive_the_trip_as_rgba() {
    for (color, pixel, want) in [
        (png::ColorType::Rgba, vec![1, 2, 3, 4], [1, 2, 3, 4]),
        (png::ColorType::Rgb, vec![9, 8, 7], [9, 8, 7, 255]),
        (png::ColorType::Grayscale, vec![5], [5, 5, 5, 255]),
    ] {
        let mut data = Vec::new();
        let mut enc = png::Encoder::new(&mut data, 2, 1);
        enc.set_color(color);
        enc.write_header().unwrap().write_image_data(&pixel.repeat(2)).unwrap();
        let img = decode(&data).unwrap();
        assert_eq!((img.width, img.height, img.bytes.to_vec()), (2, 1, want.repeat(2)));
    }
}
