use crate::{ValidationError, edition::digest, invalid, read};
use hayro::{
    PixmapSettings, RenderCache, RenderSettings,
    hayro_interpret::InterpreterSettings,
    hayro_syntax::{Pdf, page::Rotation},
    render,
    vello_cpu::{Pixmap, color::palette::css::WHITE},
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub(crate) struct Book {
    pdf: Pdf,
    text: lopdf::Document,
    path: PathBuf,
}

impl Book {
    pub(crate) fn open(path: &Path) -> Result<Self, ValidationError> {
        let bytes = read(path)?;
        if digest(&bytes) != crate::data::SOURCE_SHA {
            return Err(invalid(
                path,
                "PDF SHA-256 does not match the pinned edition",
            ));
        }
        Self::parse(bytes, path)
    }

    fn parse(bytes: Vec<u8>, path: &Path) -> Result<Self, ValidationError> {
        let text = lopdf::Document::load_mem(&bytes)
            .map_err(|e| invalid(path, format!("text parser: {e}")))?;
        let pdf = Pdf::new(bytes).map_err(|e| invalid(path, format!("render parser: {e}")))?;
        if pdf.pages().len() != 24 || text.get_pages().len() != 24 {
            return Err(invalid(path, "expected 24 pages"));
        }
        if pdf
            .pages()
            .iter()
            .any(|p| !matches!(p.rotation(), Rotation::None))
            || text.get_pages().values().any(|id| {
                text.get_object(*id)
                    .ok()
                    .and_then(|o| o.as_dict().ok())
                    .and_then(|d| d.get(b"Rotate").ok())
                    .and_then(|o| o.as_i64().ok())
                    .is_some_and(|n| n != 0)
            })
        {
            return Err(invalid(path, "unexpected page rotation"));
        }
        Ok(Self {
            pdf,
            text,
            path: path.to_owned(),
        })
    }

    pub(crate) fn text(&self, page: u32) -> Result<String, ValidationError> {
        let text = self
            .text
            .extract_text(&[page])
            .map_err(|e| invalid(&self.path, format!("page {page} text: {e}")))?;
        if text.trim().is_empty() {
            return Err(invalid(
                &self.path,
                format!("page {page} has no searchable text"),
            ));
        }
        Ok(text)
    }

    pub(crate) fn render<'a>(
        &'a self,
        page: u32,
        scale: f32,
        cache: &RenderCache<'a>,
    ) -> Result<Pixmap, ValidationError> {
        let p = self
            .pdf
            .pages()
            .get(page.saturating_sub(1) as usize)
            .ok_or_else(|| invalid(&self.path, format!("invalid page {page}")))?;
        let (w, h) = p.render_dimensions();
        if page == 0
            || !w.is_finite()
            || !h.is_finite()
            || w <= 0.0
            || h <= 0.0
            || w * scale > u16::MAX as f32
            || h * scale > u16::MAX as f32
            || (w * scale) as f64 * (h * scale) as f64 > 100_000_000.0
        {
            return Err(invalid(
                &self.path,
                format!("page {page} dimensions exceed render limit"),
            ));
        }
        let warnings = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&warnings);
        let interpreter = InterpreterSettings {
            warning_sink: Arc::new(move |w| {
                if let Ok(mut list) = sink.lock() {
                    list.push(format!("{w:?}"));
                }
            }),
            ..InterpreterSettings::default()
        };
        let pix = render(
            p,
            cache,
            &interpreter,
            &RenderSettings::default(),
            &PixmapSettings {
                x_scale: scale,
                y_scale: scale,
                bg_color: WHITE,
            },
        );
        let warnings = warnings
            .lock()
            .map_err(|_| invalid(&self.path, "warning sink poisoned"))?;
        if !warnings.is_empty() {
            return Err(invalid(
                &self.path,
                format!("page {page} render warnings: {}", warnings.join(", ")),
            ));
        }
        Ok(pix)
    }
}

pub(crate) fn crop(pix: &Pixmap, bounds: [f64; 4], path: &Path) -> Result<Pixmap, ValidationError> {
    let [a, b, c, d] = bounds;
    if !(0.0 <= a && a < c && c <= 1.0 && 0.0 <= b && b < d && d <= 1.0) {
        return Err(invalid(path, "invalid crop bounds"));
    }
    let (w, h) = (usize::from(pix.width()), usize::from(pix.height()));
    let (x0, y0, x1, y1) = (
        (a * w as f64).floor() as usize,
        (b * h as f64).floor() as usize,
        ((c * w as f64).ceil() as usize).min(w),
        ((d * h as f64).ceil() as usize).min(h),
    );
    if x0 >= x1 || y0 >= y1 || pix.data().len() != w * h {
        return Err(invalid(path, "empty or invalid crop"));
    }
    let (cw, ch) = (x1 - x0, y1 - y0);
    let mut out = Pixmap::new(
        u16::try_from(cw).map_err(|_| invalid(path, "crop width"))?,
        u16::try_from(ch).map_err(|_| invalid(path, "crop height"))?,
    );
    for y in 0..ch {
        out.data_mut()[y * cw..(y + 1) * cw]
            .copy_from_slice(&pix.data()[(y + y0) * w + x0..(y + y0) * w + x1]);
    }
    Ok(out)
}

pub(crate) fn png(pix: Pixmap, path: &Path) -> Result<Vec<u8>, ValidationError> {
    pix.into_png()
        .map_err(|e| invalid(path, format!("PNG encoding: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounded_crops_and_bounds() {
        let p = Path::new("synthetic");
        let pix = Pixmap::new(10, 8);
        let out = crop(&pix, [0.11, 0.2, 0.91, 1.0], p).unwrap();
        assert_eq!((out.width(), out.height()), (9, 7));
        for b in [
            [0.0, 0.0, 0.0, 1.0],
            [-0.1, 0.0, 1.0, 1.0],
            [0.0, 0.0, f64::NAN, 1.0],
        ] {
            assert!(crop(&pix, b, p).is_err());
        }
    }
}

#[cfg(test)]
mod synthetic_tests {
    use super::*;
    use lopdf::{Document, Object, Stream, dictionary};

    fn synthetic(pages: usize, rotation: i64) -> Vec<u8> {
        let mut doc = Document::with_version("1.4");
        let tree = doc.new_object_id();
        let font = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Courier",
        });
        let stream = doc.add_object(Stream::new(
            dictionary! {},
            b"BT /F1 12 Tf 10 50 Td (Synthetic witness) Tj ET".to_vec(),
        ));
        let mut kids: Vec<Object> = Vec::new();
        for _ in 0..pages {
            let page = doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => tree, "Contents" => stream, "Rotate" => rotation,
            });
            kids.push(page.into());
        }
        doc.objects.insert(
            tree,
            Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => kids, "Count" => pages as i64,
                "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
                "MediaBox" => vec![0.into(), 0.into(), 100.into(), 80.into()],
            }),
        );
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
        doc.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn synthetic_text_render_and_rotation() {
        let path = Path::new("synthetic.pdf");
        let bytes = synthetic(24, 0);
        let book = Book::parse(bytes.clone(), path).unwrap();
        assert!(book.text(1).unwrap().contains("Synthetic witness"));
        let cache = RenderCache::new();
        let pix = book.render(1, 1.5, &cache).unwrap();
        assert_eq!((pix.width(), pix.height()), (150, 120));
        assert!(
            png(crop(&pix, [0.0, 0.0, 0.5, 0.5], path).unwrap(), path)
                .unwrap()
                .starts_with(b"\x89PNG")
        );
        assert!(book.render(0, 1.5, &cache).is_err());
        assert!(Book::parse(synthetic(24, 90), path).is_err());
        assert!(Book::parse(synthetic(1, 0), path).is_err());
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("synthetic.pdf");
        std::fs::write(&file, &bytes).unwrap();
        assert!(Book::open(&file).is_err());
        assert_eq!(std::fs::read(file).unwrap(), bytes);
    }
}
