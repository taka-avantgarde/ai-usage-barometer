use crate::model::Row;
use crate::palette::{ACCENT_ORANGE, BG_GAUGE, BLUE_ON, SWITCH_OFF};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
    Grouped,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub bar_w: f32,
    pub bar_h: f32,
    pub row_h: f32,
    pub pad: f32,
    pub gap: f32,
    pub corner: f32,
    pub font_size: f32,
    pub small_size: f32,
    pub show_service: bool,
    pub show_resets: bool,
    pub pct_suffix: bool,
}

impl Metrics {
    pub fn float() -> Self {
        Self {
            bar_w: 40.0,
            bar_h: 9.0,
            row_h: 19.0,
            pad: 9.0,
            gap: 10.0,
            corner: 10.0,
            font_size: 11.5,
            small_size: 9.5,
            show_service: true,
            show_resets: false,
            pct_suffix: true,
        }
    }

    pub fn panel() -> Self {
        Self {
            bar_w: 150.0,
            bar_h: 11.0,
            row_h: 36.0,
            pad: 16.0,
            gap: 10.0,
            corner: 12.0,
            font_size: 13.0,
            small_size: 10.0,
            show_service: true,
            show_resets: true,
            pct_suffix: true,
        }
    }
}

pub trait TextMeasurer {
    fn measure_width(&self, text: &str, font_px: f32, bold: bool) -> f32;
}

#[cfg(test)]
pub struct EstimatorMeasurer;

#[cfg(test)]
impl TextMeasurer for EstimatorMeasurer {
    fn measure_width(&self, text: &str, font_px: f32, bold: bool) -> f32 {
        let factor = if bold { 0.60 } else { 0.56 };
        let mut w = 0.0f32;
        for ch in text.chars() {
            w += match ch {
                ' ' | '!' | '|' | '.' | ',' | ':' => font_px * 0.28,
                'i' | 'l' | 'I' | '1' => font_px * 0.34,
                'm' | 'w' | 'M' | 'W' | '%' => font_px * 0.80,
                c if c.is_ascii() => font_px * factor,
                _ => font_px * 0.95,
            };
        }
        w.ceil()
    }
}

pub fn pct_text(r: &Row, pct_suffix: bool) -> String {
    if r.left < 0 {
        "--".to_string()
    } else if pct_suffix {
        format!("{}%", r.left)
    } else {
        r.left.to_string()
    }
}

pub fn group_rows(rows: &[Row]) -> Vec<(String, Vec<&Row>)> {
    let mut order: Vec<String> = Vec::new();
    let mut groups: Vec<Vec<&Row>> = Vec::new();
    for r in rows {
        if let Some(idx) = order.iter().position(|s| s == &r.service) {
            groups[idx].push(r);
        } else {
            order.push(r.service.clone());
            groups.push(vec![r]);
        }
    }
    order.into_iter().zip(groups).collect()
}

pub fn build_tooltip(rows: &[Row], errors: &[String]) -> Option<String> {
    let mut lines = Vec::new();
    for r in rows {
        if r.left >= 0 {
            if !r.resets.is_empty() {
                lines.push(format!(
                    "{} {}: {}% left · recovers in {}",
                    r.service, r.label, r.left, r.resets
                ));
            } else {
                lines.push(format!("{} {}: {}% left", r.service, r.label, r.left));
            }
        }
    }
    lines.extend(errors.iter().cloned());
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

pub fn desired_size(
    axis: Axis,
    m: &Metrics,
    rows: &[Row],
    errors: &[String],
    update_available: bool,
    measurer: &dyn TextMeasurer,
    scale: f32,
) -> (u32, u32) {
    let pad = m.pad * scale;
    let gap = m.gap * scale;
    let row_h = m.row_h * scale;
    let bar_w = m.bar_w * scale;
    let font_px = m.font_size * scale;
    let empty = rows.is_empty() && errors.is_empty();

    match axis {
        Axis::Grouped => {
            let gs = group_rows(rows);
            let mut service_col = 0.0f32;
            for (svc, _) in &gs {
                service_col = service_col.max(measurer.measure_width(svc, font_px, false));
            }
            let pct_w = measurer.measure_width("100%", font_px, false);
            let mut widest = 0.0f32;
            for (_, items) in &gs {
                let mut w = 0.0f32;
                for r in items {
                    w += measurer.measure_width(&r.label, font_px, false) + 4.0 * scale + bar_w;
                    if r.pct {
                        w += 4.0 * scale + pct_w;
                    }
                    w += gap;
                }
                widest = widest.max((w - gap).max(0.0));
            }
            for e in errors {
                let ew = measurer.measure_width(e, font_px, false) - service_col - 8.0 * scale;
                widest = widest.max(ew);
            }
            let mut w = pad * 2.0 + service_col + 8.0 * scale + widest;
            if update_available {
                w += 14.0 * scale;
            }
            let h = pad * 2.0 + ((gs.len() + errors.len()) as f32) * row_h;
            let fw = if empty { 140.0 * scale } else { w.max(60.0 * scale) };
            let fh = h.max(36.0 * scale);
            (fw.ceil() as u32, fh.ceil() as u32)
        }
        Axis::Horizontal => {
            let mut w = pad * 2.0;
            if update_available {
                w += 14.0 * scale;
            }
            let mut first = true;
            let pct_w = measurer.measure_width("100%", font_px, false);
            for r in rows {
                if !first {
                    w += gap;
                }
                let lbl = if m.show_service {
                    format!("{} {}", r.service, r.label)
                } else {
                    r.label.clone()
                };
                w += measurer.measure_width(&lbl, font_px, false) + 6.0 * scale + bar_w;
                if r.pct {
                    w += 6.0 * scale + pct_w;
                }
                first = false;
            }
            for e in errors {
                if !first {
                    w += gap;
                }
                w += measurer.measure_width(e, font_px, false);
                first = false;
            }
            let fw = if empty { 140.0 * scale } else { w };
            let fh = row_h + pad * 2.0;
            (fw.ceil() as u32, fh.ceil() as u32)
        }
        Axis::Vertical => {
            let mut lw = 0.0f32;
            let mut pw = 0.0f32;
            for r in rows {
                let lbl = if m.show_service {
                    format!("{} {}", r.service, r.label)
                } else {
                    r.label.clone()
                };
                lw = lw.max(measurer.measure_width(&lbl, font_px, false));
                if r.pct {
                    pw = pw.max(measurer.measure_width("100%", font_px, false));
                }
            }
            let mut w = lw + 8.0 * scale + bar_w;
            if pw > 0.0 {
                w += 8.0 * scale + pw;
            }
            for e in errors {
                w = w.max(measurer.measure_width(e, font_px, false));
            }
            let h = (pad * 2.0 + ((rows.len() + errors.len()) as f32) * row_h).max(60.0 * scale);
            let fw = if empty { 240.0 * scale } else { w + pad * 2.0 };
            (fw.ceil() as u32, h.ceil() as u32)
        }
    }
}

/// Premultiplied BGRA pixel canvas suitable directly for Win32 `UpdateLayeredWindow` and `CreateIconIndirect`.
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize) * 4;
        Self {
            width,
            height,
            pixels: vec![0u8; len],
        }
    }

    #[inline]
    pub fn blend_pixel(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8, alpha: u8) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || alpha == 0 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        let sa = alpha as f32 / 255.0;
        let inv = 1.0 - sa;

        let sr = (r as f32) * sa;
        let sg = (g as f32) * sa;
        let sb = (b as f32) * sa;

        let db = self.pixels[idx] as f32;
        let dg = self.pixels[idx + 1] as f32;
        let dr = self.pixels[idx + 2] as f32;
        let da = self.pixels[idx + 3] as f32 / 255.0;

        let out_b = (sb + db * inv).round().clamp(0.0, 255.0) as u8;
        let out_g = (sg + dg * inv).round().clamp(0.0, 255.0) as u8;
        let out_r = (sr + dr * inv).round().clamp(0.0, 255.0) as u8;
        let out_a = ((sa + da * inv) * 255.0).round().clamp(0.0, 255.0) as u8;

        self.pixels[idx] = out_b;
        self.pixels[idx + 1] = out_g;
        self.pixels[idx + 2] = out_r;
        self.pixels[idx + 3] = out_a;
    }

    fn round_rect_sdf(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
        let rr = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let qx = (px - cx).abs() - (w * 0.5 - rr);
        let qy = (py - cy).abs() - (h * 0.5 - rr);
        let ox = qx.max(0.0);
        let oy = qy.max(0.0);
        (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - rr
    }

    pub fn fill_round_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        col: (u8, u8, u8, u8),
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let x0 = (x - 1.0).floor().max(0.0) as i32;
        let y0 = (y - 1.0).floor().max(0.0) as i32;
        let x1 = (x + w + 1.0).ceil().min(self.width as f32) as i32;
        let y1 = (y + h + 1.0).ceil().min(self.height as f32) as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                let d = Self::round_rect_sdf(px as f32 + 0.5, py as f32 + 0.5, x, y, w, h, r);
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let a = (cov * col.3 as f32).round() as u8;
                    self.blend_pixel(px, py, col.0, col.1, col.2, a);
                }
            }
        }
    }

    pub fn stroke_round_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        stroke_w: f32,
        col: (u8, u8, u8, u8),
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let half = stroke_w * 0.5;
        let x0 = (x - stroke_w - 1.0).floor().max(0.0) as i32;
        let y0 = (y - stroke_w - 1.0).floor().max(0.0) as i32;
        let x1 = (x + w + stroke_w + 1.0).ceil().min(self.width as f32) as i32;
        let y1 = (y + h + stroke_w + 1.0).ceil().min(self.height as f32) as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                let d = Self::round_rect_sdf(px as f32 + 0.5, py as f32 + 0.5, x, y, w, h, r);
                let cov = (half + 0.5 - d.abs()).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let a = (cov * col.3 as f32).round() as u8;
                    self.blend_pixel(px, py, col.0, col.1, col.2, a);
                }
            }
        }
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: (u8, u8, u8, u8)) {
        self.fill_round_rect(x, y, w, h, 0.0, col);
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, col: (u8, u8, u8, u8)) {
        let x0 = (cx - r - 1.0).floor().max(0.0) as i32;
        let y0 = (cy - r - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + r + 1.0).ceil().min(self.width as f32) as i32;
        let y1 = (cy + r + 1.0).ceil().min(self.height as f32) as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = px as f32 + 0.5 - cx;
                let dy = py as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt() - r;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let a = (cov * col.3 as f32).round() as u8;
                    self.blend_pixel(px, py, col.0, col.1, col.2, a);
                }
            }
        }
    }

    pub fn draw_hline(&mut self, x: f32, y: f32, w: f32, col: (u8, u8, u8, u8)) {
        self.fill_rect(x, y, w, 1.0, col);
    }

    /// Battery-style bar: filled portion is remaining capacity; staggered dotted tail is spent.
    pub fn draw_battery_bar(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        left: i32,
        rgb: (u8, u8, u8),
        scale: f32,
    ) {
        let v = left.clamp(0, 100) as f32;
        let fill_w = w * v / 100.0;
        let col = (rgb.0, rgb.1, rgb.2, 255);
        if fill_w >= 1.0 {
            self.fill_round_rect(x, y, fill_w, h, 2.5 * scale, col);
        }
        let pitch = 2.2 * scale;
        let dot = 0.9 * scale;
        let mut dx = x + fill_w + 1.4 * scale;
        while dx < x + w - dot {
            let mut dy = y + 0.6 * scale;
            let mut row_idx = 0usize;
            while dy < y + h - dot {
                let xx = dx + if row_idx % 2 == 1 { pitch * 0.5 } else { 0.0 };
                if xx < x + w - dot {
                    self.fill_rect(xx, dy, dot, dot, col);
                }
                dy += pitch;
                row_idx += 1;
            }
            dx += pitch;
        }
    }

    /// Orange upward update indicator arrow (drawn geometrically so no font glyph can fail).
    pub fn draw_update_arrow(&mut self, x: f32, y: f32, scale: f32) {
        let w = 8.0 * scale;
        let h = 11.0 * scale;
        let x0 = x.floor().max(0.0) as i32;
        let y0 = y.floor().max(0.0) as i32;
        let x1 = (x + w + 1.0).ceil().min(self.width as f32) as i32;
        let y1 = (y + h + 1.0).ceil().min(self.height as f32) as i32;
        let tip_x = x + 4.0 * scale;
        let head_h = 6.0 * scale;
        for py in y0..y1 {
            let ly = (py as f32 + 0.5) - y;
            if (0.0..=head_h).contains(&ly) {
                let half_span = (ly / head_h) * (4.0 * scale);
                for px in x0..x1 {
                    let lx = px as f32 + 0.5;
                    if (lx - tip_x).abs() <= half_span {
                        self.blend_pixel(
                            px,
                            py,
                            ACCENT_ORANGE.0,
                            ACCENT_ORANGE.1,
                            ACCENT_ORANGE.2,
                            255,
                        );
                    }
                }
            }
        }
        self.fill_rect(x + 2.6 * scale, y + 5.8 * scale, 2.8 * scale, 5.2 * scale, ACCENT_ORANGE);
    }

    pub fn draw_pill_switch(&mut self, x: f32, cy: f32, on: bool, small: bool, dimmed: bool, scale: f32) {
        let w = (if small { 38.0 } else { 42.0 }) * scale;
        let h = (if small { 22.0 } else { 24.0 }) * scale;
        let y = cy - h * 0.5;
        let mut track = if on { BLUE_ON } else { SWITCH_OFF };
        if dimmed {
            track.3 = 90;
        }
        self.fill_round_rect(x, y, w, h, h * 0.5, track);
        let knob_r = (h - 4.0 * scale) * 0.5;
        let knob_cx = if on {
            x + w - knob_r - 2.0 * scale
        } else {
            x + knob_r + 2.0 * scale
        };
        let knob_a = if dimmed { 128 } else { 255 };
        self.fill_circle(knob_cx, cy, knob_r, (255, 255, 255, knob_a));
    }

    /// Composite a grayscale glyph-coverage mask DIB (rendered white-on-black by GDI) in `color`.
    pub fn composite_glyph_mask(
        &mut self,
        mask_bgra: &[u8],
        mask_w: u32,
        mask_h: u32,
        dst_x: i32,
        dst_y: i32,
        color: (u8, u8, u8, u8),
    ) {
        for my in 0..mask_h {
            for mx in 0..mask_w {
                let mi = ((my as usize) * (mask_w as usize) + (mx as usize)) * 4;
                if mi + 2 >= mask_bgra.len() {
                    break;
                }
                let b = mask_bgra[mi] as u16;
                let g = mask_bgra[mi + 1] as u16;
                let r = mask_bgra[mi + 2] as u16;
                let cov = ((r + g + b) / 3) as u16;
                if cov == 0 {
                    continue;
                }
                let alpha = ((cov * color.3 as u16) / 255) as u8;
                self.blend_pixel(
                    dst_x + mx as i32,
                    dst_y + my as i32,
                    color.0,
                    color.1,
                    color.2,
                    alpha,
                );
            }
        }
    }
}

/// Renders a square live icon for Windows System Tray or Taskbar button (compact stacked bars).
pub fn render_square_icon_bgra(
    rows: &[Row],
    has_errors: bool,
    update_available: bool,
    size_px: u32,
) -> Canvas {
    let n = size_px.max(16);
    let nf = n as f32;
    let mut c = Canvas::new(n, n);
    c.fill_round_rect(0.0, 0.0, nf, nf, nf * 0.22, (BG_GAUGE.0, BG_GAUGE.1, BG_GAUGE.2, 255));

    let pad = (nf * 0.14).max(2.0);
    let span = nf - pad * 2.0;

    if rows.is_empty() {
        let fallback_col = if has_errors {
            (ACCENT_ORANGE.0, ACCENT_ORANGE.1, ACCENT_ORANGE.2)
        } else {
            (0x8F, 0x96, 0xA6)
        };
        let bar_h = (nf * 0.13).max(2.0);
        c.fill_round_rect(
            pad,
            nf * 0.5 - bar_h * 0.5,
            span * 0.55,
            bar_h,
            bar_h * 0.35,
            (fallback_col.0, fallback_col.1, fallback_col.2, 255),
        );
    } else {
        // Show one dominant (lowest-remaining) bar per service in Claude -> Codex -> Gemini order
        let gs = group_rows(rows);
        let display_bars: Vec<((u8, u8, u8), i32)> = if n <= 32 {
            gs.iter()
                .take(3)
                .filter_map(|(_, items)| {
                    items
                        .iter()
                        .min_by_key(|r| r.left)
                        .map(|r| (r.color, r.left))
                })
                .collect()
        } else {
            rows.iter().take(6).map(|r| (r.color, r.left)).collect()
        };
        let count = display_bars.len().max(1);
        let total_avail = nf - pad * 2.0;
        let gap = if count <= 1 {
            0.0
        } else {
            (total_avail * 0.10 / (count as f32 - 1.0)).max(1.0)
        };
        let bar_h = ((total_avail - gap * (count as f32 - 1.0)) / count as f32).max(2.0);
        let start_y = pad;
        for (i, (rgb, left)) in display_bars.iter().enumerate() {
            let y = start_y + (i as f32) * (bar_h + gap);
            c.fill_round_rect(
                pad,
                y,
                span,
                bar_h,
                (bar_h * 0.25).max(1.0),
                (0x33, 0x3A, 0x42, 255),
            );
            let fw = (span * (*left).clamp(0, 100) as f32 / 100.0).max(if *left > 0 { 1.5 } else { 0.0 });
            if fw > 0.0 {
                c.fill_round_rect(
                    pad,
                    y,
                    fw,
                    bar_h,
                    (bar_h * 0.25).max(1.0),
                    (rgb.0, rgb.1, rgb.2, 255),
                );
            }
        }
    }

    if update_available {
        let dot_r = (nf * 0.13).max(2.2);
        c.fill_circle(nf - dot_r - 1.0, dot_r + 1.0, dot_r, ACCENT_ORANGE);
    }

    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_icon_and_battery_bar_render_nonzero_pixels() {
        let rows = vec![
            Row {
                service: "Claude".into(),
                label: "5h".into(),
                left: 80,
                color: (0xC6, 0x6D, 0x28),
                resets: "2h 10m".into(),
                pct: true,
            },
            Row {
                service: "Codex".into(),
                label: "1w".into(),
                left: 45,
                color: (0x1A, 0x8B, 0xA6),
                resets: "3d 1h".into(),
                pct: true,
            },
            Row {
                service: "Gemini".into(),
                label: "5h".into(),
                left: 95,
                color: (0x15, 0x8F, 0x6A),
                resets: "4h 00m".into(),
                pct: true,
            },
        ];
        let icon = render_square_icon_bgra(&rows, false, true, 32);
        assert_eq!(icon.pixels.len(), 32 * 32 * 4);
        let opaque = icon.pixels.chunks_exact(4).filter(|p| p[3] == 255).count();
        assert!(opaque > 500);

        let tip = build_tooltip(&rows, &[]).unwrap();
        assert!(tip.contains("Claude 5h: 80% left · recovers in 2h 10m"));

        let sz = desired_size(
            Axis::Grouped,
            &Metrics::float(),
            &rows,
            &[],
            false,
            &EstimatorMeasurer,
            1.0,
        );
        assert!(sz.0 >= 100 && sz.1 >= 50);
    }
}
