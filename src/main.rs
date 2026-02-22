use eframe::egui;
use egui::{ColorImage, TextureHandle, TextureOptions, ViewportBuilder};
use screenshots::Screen;
use std::time::Duration;

const CAPTURE_RADIUS: u32 = 15;  // pixels around cursor (total = 2*RADIUS+1 = 31x31)
const PIXEL_SIZE: u32 = 16;      // each captured pixel -> 16x16 block in window
const REFRESH_MS: u64 = 50;      // ~20 fps

fn get_cursor_pos() -> (i32, i32) {
    use mouse_position::mouse_position::Mouse;
    match Mouse::get_mouse_position() {
        Mouse::Position { x, y } => (x, y),
        Mouse::Error => (0, 0),
    }
}

struct PixelMagnifier {
    texture: Option<TextureHandle>,
    last_update: std::time::Instant,
}

impl Default for PixelMagnifier {
    fn default() -> Self {
        Self {
            texture: None,
            last_update: std::time::Instant::now(),
        }
    }
}

impl eframe::App for PixelMagnifier {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_update.elapsed() >= Duration::from_millis(REFRESH_MS) {
            self.last_update = std::time::Instant::now();
            self.capture_and_update(ctx);
        }

        ctx.request_repaint_after(Duration::from_millis(REFRESH_MS));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Pixel Magnifier");
            ui.label(format!(
                "Capturing {}x{} pixels -> {}px blocks each",
                CAPTURE_RADIUS * 2 + 1,
                CAPTURE_RADIUS * 2 + 1,
                PIXEL_SIZE
            ));

            if let Some(tex) = &self.texture {
                ui.image(tex);
            } else {
                ui.label("Initializing capture...");
            }
        });
    }
}

impl PixelMagnifier {
    fn capture_and_update(&mut self, ctx: &egui::Context) {
        let (cx, cy) = get_cursor_pos();
        let screens = Screen::all().unwrap_or_default();

        let screen = screens.iter().find(|s| {
            let info = &s.display_info;
            cx >= info.x
                && cx < info.x + info.width as i32
                && cy >= info.y
                && cy < info.y + info.height as i32
        });

        let screen = match screen {
            Some(s) => s,
            None => return,
        };

        let info = &screen.display_info;
        let r = CAPTURE_RADIUS as i32;
        let dim = (CAPTURE_RADIUS * 2 + 1) as i32;

        let x0 = (cx - r).max(info.x);
        let y0 = (cy - r).max(info.y);
        let x1 = (cx + r + 1).min(info.x + info.width as i32);
        let y1 = (cy + r + 1).min(info.y + info.height as i32);

        let cap_w = (x1 - x0) as u32;
        let cap_h = (y1 - y0) as u32;

        let image = match screen.capture_area(x0 - info.x, y0 - info.y, cap_w, cap_h) {
            Ok(img) => img,
            Err(_) => return,
        };

        let out_w = (dim as u32) * PIXEL_SIZE;
        let out_h = (dim as u32) * PIXEL_SIZE;
        let mut pixels: Vec<egui::Color32> =
            vec![egui::Color32::BLACK; (out_w * out_h) as usize];

        // screenshots returns ImageBuffer<Rgba<u8>, Vec<u8>> -- use as_raw()
        let raw: &[u8] = image.as_raw();

        for py in 0..dim as u32 {
            for px in 0..dim as u32 {
                let src_x = (cx - r - x0) as u32 + px;
                let src_y = (cy - r - y0) as u32 + py;

                let color = if src_x < cap_w && src_y < cap_h {
                    let idx = ((src_y * cap_w + src_x) * 4) as usize;
                    if idx + 3 < raw.len() {
                        egui::Color32::from_rgba_unmultiplied(
                            raw[idx],
                            raw[idx + 1],
                            raw[idx + 2],
                            raw[idx + 3],
                        )
                    } else {
                        egui::Color32::BLACK
                    }
                } else {
                    egui::Color32::DARK_GRAY
                };

                for by in 0..PIXEL_SIZE {
                    for bx in 0..PIXEL_SIZE {
                        let ox = px * PIXEL_SIZE + bx;
                        let oy = py * PIXEL_SIZE + by;

                        // 1px grid border: slightly darken
                        let is_border = bx == 0 || by == 0;
                        let final_color = if is_border {
                            let [r, g, b, a] = color.to_array();
                            egui::Color32::from_rgba_unmultiplied(
                                r / 2, g / 2, b / 2, a,
                            )
                        } else {
                            color
                        };

                        pixels[(oy * out_w + ox) as usize] = final_color;
                    }
                }
            }
        }

        // White border around the center pixel (cursor position)
        let center = CAPTURE_RADIUS;
        for bx in 0..PIXEL_SIZE {
            for by in 0..PIXEL_SIZE {
                if bx == 0 || by == 0 || bx == PIXEL_SIZE - 1 || by == PIXEL_SIZE - 1 {
                    let ox = center * PIXEL_SIZE + bx;
                    let oy = center * PIXEL_SIZE + by;
                    pixels[(oy * out_w + ox) as usize] = egui::Color32::WHITE;
                }
            }
        }

        let color_image = ColorImage {
            size: [out_w as usize, out_h as usize],
            pixels,
        };

        self.texture = Some(ctx.load_texture(
            "magnifier",
            color_image,
            TextureOptions::NEAREST,
        ));
    }
}

fn main() -> eframe::Result<()> {
    let win_size = ((CAPTURE_RADIUS * 2 + 1) * PIXEL_SIZE + 20) as f32;

    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([win_size, win_size + 60.0])
            .with_resizable(true)
            .with_always_on_top()
            .with_decorations(true),
        ..Default::default()
    };

    eframe::run_native(
        "Pixel Magnifier",
        options,
        Box::new(|_cc| Box::new(PixelMagnifier::default())),
    )
}
