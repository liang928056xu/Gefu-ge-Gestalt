use std::path::PathBuf;

use fontdue::{Font, FontSettings};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::wert::Farbe;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rechteck {
    pub x: f32,
    pub y: f32,
    pub breite: f32,
    pub hoehe: f32,
}

impl Rechteck {
    pub fn neu(x: f32, y: f32, breite: f32, hoehe: f32) -> Self {
        Self {
            x,
            y,
            breite: breite.max(0.0),
            hoehe: hoehe.max(0.0),
        }
    }

    pub fn rechts(&self) -> f32 {
        self.x + self.breite
    }

    pub fn unten(&self) -> f32 {
        self.y + self.hoehe
    }

    pub fn enthaelt(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.rechts() && y >= self.y && y <= self.unten()
    }

    pub fn schneiden(&self, other: &Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let r = self.rechts().min(other.rechts());
        let u = self.unten().min(other.unten());
        Self::neu(x, y, (r - x).max(0.0), (u - y).max(0.0))
    }

    pub fn innen(&self, rand: f32) -> Self {
        Self::neu(
            self.x + rand,
            self.y + rand,
            (self.breite - rand * 2.0).max(0.0),
            (self.hoehe - rand * 2.0).max(0.0),
        )
    }
}

pub struct Schrift {
    pub font: Font,
    pub name: String,
}

impl Schrift {
    pub fn laden() -> Result<Self, String> {
        let mut kandidaten: Vec<PathBuf> = Vec::new();
        if let Ok(p) = std::env::var("GESTALT_SCHRIFT") {
            kandidaten.push(PathBuf::from(p));
        }
        for p in [
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/SFNS.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "C:\\Windows\\Fonts\\arial.ttf",
            "C:\\Windows\\Fonts\\segoeui.ttf",
        ] {
            kandidaten.push(PathBuf::from(p));
        }
        for pfad in kandidaten {
            if !pfad.exists() {
                continue;
            }
            let daten = match std::fs::read(&pfad) {
                Ok(d) => d,
                Err(_) => continue,
            };
            if let Ok(font) = Font::from_bytes(daten, FontSettings::default()) {
                return Ok(Self {
                    font,
                    name: pfad.display().to_string(),
                });
            }
        }
        Err("Es wurde keine verwendbare Schrift gefunden. Setze GESTALT_SCHRIFT auf eine .ttf-Datei.".into())
    }

    pub fn breite(&self, text: &str, groesse: f32) -> f32 {
        text.chars()
            .map(|c| self.font.metrics(c, groesse).advance_width)
            .sum()
    }

    pub fn zeilenhoehe(&self, groesse: f32) -> f32 {
        self.font
            .horizontal_line_metrics(groesse)
            .map(|m| m.new_line_size)
            .unwrap_or(groesse * 1.3)
    }

    pub fn schreibe(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        groesse: f32,
        farbe: Farbe,
        clip: Rechteck,
    ) {
        let Some(metriken) = self.font.horizontal_line_metrics(groesse) else {
            return;
        };
        let baseline = y + metriken.ascent;
        let mut cursor = x;
        for c in text.chars() {
            let (m, bitmap) = self.font.rasterize(c, groesse);
            let gx = cursor + m.xmin as f32;
            let gy = baseline - m.ymin as f32 - m.height as f32;
            if m.width > 0 && m.height > 0 {
                let ziel = Rechteck::neu(gx, gy, m.width as f32, m.height as f32).schneiden(&clip);
                if ziel.breite > 0.5 {
                    blend_glyphe(pixmap, &bitmap, m.width, m.height, gx, gy, farbe, clip);
                }
            }
            cursor += m.advance_width;
            if cursor > clip.rechts() + groesse {
                break;
            }
        }
    }
}

fn blend_glyphe(
    pixmap: &mut Pixmap,
    bitmap: &[u8],
    bw: usize,
    bh: usize,
    x: f32,
    y: f32,
    farbe: Farbe,
    clip: Rechteck,
) {
    let breite = pixmap.width() as i32;
    let hoehe = pixmap.height() as i32;
    let daten = pixmap.data_mut();
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    for gy in 0..bh {
        let py = y0 + gy as i32;
        if py < 0 || py >= hoehe {
            continue;
        }
        if (py as f32) < clip.y || (py as f32) >= clip.unten() {
            continue;
        }
        for gx in 0..bw {
            let px = x0 + gx as i32;
            if px < 0 || px >= breite {
                continue;
            }
            if (px as f32) < clip.x || (px as f32) >= clip.rechts() {
                continue;
            }
            let abdeckung = bitmap[gy * bw + gx] as f32 / 255.0;
            if abdeckung <= 0.001 {
                continue;
            }
            let idx = ((py * breite + px) * 4) as usize;
            let sa = (farbe.alpha as f32 / 255.0) * abdeckung;
            let sr = farbe.rot as f32 / 255.0;
            let sg = farbe.gruen as f32 / 255.0;
            let sb = farbe.blau as f32 / 255.0;
            let da = daten[idx + 3] as f32 / 255.0;
            let dr = daten[idx] as f32 / 255.0;
            let dg = daten[idx + 1] as f32 / 255.0;
            let db = daten[idx + 2] as f32 / 255.0;
            let oa = sa + da * (1.0 - sa);
            if oa <= 0.0 {
                continue;
            }
            let or = (sr * sa + dr * da * (1.0 - sa)) / oa;
            let og = (sg * sa + dg * da * (1.0 - sa)) / oa;
            let ob = (sb * sa + db * da * (1.0 - sa)) / oa;
            daten[idx] = (or * 255.0).clamp(0.0, 255.0) as u8;
            daten[idx + 1] = (og * 255.0).clamp(0.0, 255.0) as u8;
            daten[idx + 2] = (ob * 255.0).clamp(0.0, 255.0) as u8;
            daten[idx + 3] = (oa * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
}

pub fn farbe(f: Farbe) -> Color {
    Color::from_rgba8(f.rot, f.gruen, f.blau, f.alpha)
}

pub fn rechteck(pixmap: &mut Pixmap, r: Rechteck, f: Farbe) {
    if r.breite <= 0.0 || r.hoehe <= 0.0 {
        return;
    }
    let rect = Rect::from_xywh(r.x, r.y, r.breite, r.hoehe);
    if let Some(rect) = rect {
        let mut paint = Paint::default();
        paint.set_color(farbe(f));
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    }
}

pub fn rundrechteck(pixmap: &mut Pixmap, r: Rechteck, radius: f32, f: Farbe) {
    if r.breite <= 0.0 || r.hoehe <= 0.0 {
        return;
    }
    let radius = radius.max(0.0).min(r.breite / 2.0).min(r.hoehe / 2.0);
    if radius < 0.5 {
        rechteck(pixmap, r, f);
        return;
    }
    let mut pfad = PathBuilder::new();
    pfad.move_to(r.x + radius, r.y);
    pfad.line_to(r.rechts() - radius, r.y);
    pfad.quad_to(r.rechts(), r.y, r.rechts(), r.y + radius);
    pfad.line_to(r.rechts(), r.unten() - radius);
    pfad.quad_to(r.rechts(), r.unten(), r.rechts() - radius, r.unten());
    pfad.line_to(r.x + radius, r.unten());
    pfad.quad_to(r.x, r.unten(), r.x, r.unten() - radius);
    pfad.line_to(r.x, r.y + radius);
    pfad.quad_to(r.x, r.y, r.x + radius, r.y);
    pfad.close();
    if let Some(path) = pfad.finish() {
        let mut paint = Paint::default();
        paint.set_color(farbe(f));
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

pub fn umrandung(pixmap: &mut Pixmap, r: Rechteck, radius: f32, breite: f32, f: Farbe) {
    let mut pfad = PathBuilder::new();
    let radius = radius.max(0.0).min(r.breite / 2.0).min(r.hoehe / 2.0);
    pfad.move_to(r.x + radius, r.y);
    pfad.line_to(r.rechts() - radius, r.y);
    pfad.quad_to(r.rechts(), r.y, r.rechts(), r.y + radius);
    pfad.line_to(r.rechts(), r.unten() - radius);
    pfad.quad_to(r.rechts(), r.unten(), r.rechts() - radius, r.unten());
    pfad.line_to(r.x + radius, r.unten());
    pfad.quad_to(r.x, r.unten(), r.x, r.unten() - radius);
    pfad.line_to(r.x, r.y + radius);
    pfad.quad_to(r.x, r.y, r.x + radius, r.y);
    pfad.close();
    if let Some(path) = pfad.finish() {
        let mut paint = Paint::default();
        paint.set_color(farbe(f));
        let stroke = Stroke {
            width: breite,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    let _ = Paint::default();
}

pub fn linie(pixmap: &mut Pixmap, x1: f32, y1: f32, x2: f32, y2: f32, breite: f32, f: Farbe) {
    let mut pfad = PathBuilder::new();
    pfad.move_to(x1, y1);
    pfad.line_to(x2, y2);
    if let Some(path) = pfad.finish() {
        let mut paint = Paint::default();
        paint.set_color(farbe(f));
        let stroke = Stroke {
            width: breite,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

pub fn kreis(pixmap: &mut Pixmap, cx: f32, cy: f32, radius: f32, f: Farbe) {
    let mut pfad = PathBuilder::new();
    pfad.push_circle(cx, cy, radius);
    if let Some(path) = pfad.finish() {
        let mut paint = Paint::default();
        paint.set_color(farbe(f));
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

pub fn nach_u32(pixmap: &Pixmap) -> Vec<u32> {
    let daten = pixmap.data();
    let mut out = Vec::with_capacity(daten.len() / 4);
    for px in daten.chunks_exact(4) {
        let a = px[3] as u32;
        if a == 0 {
            out.push(0x00f6f7fa);
        } else if a == 255 {
            out.push(((px[0] as u32) << 16) | ((px[1] as u32) << 8) | px[2] as u32);
        } else {
            let r = (px[0] as u32 * 255 + a / 2) / a;
            let g = (px[1] as u32 * 255 + a / 2) / a;
            let b = (px[2] as u32 * 255 + a / 2) / a;
            out.push((r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }
    }
    out
}

pub fn exportiere_png(pixmap: &Pixmap, pfad: &std::path::Path) -> Result<(), String> {
    if let Some(eltern) = pfad.parent() {
        std::fs::create_dir_all(eltern).map_err(|e| e.to_string())?;
    }
    pixmap.save_png(pfad).map_err(|e| e.to_string())
}
