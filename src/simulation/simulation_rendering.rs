use crate::simulation::simulation::Simulation;
use macroquad::{miniquad::window::screen_size, prelude::*};

impl Simulation {
    fn get_color(&self, i: usize) -> Color {
        let field_colors = [RED, GREEN, BLUE];
        field_colors[i % field_colors.len()]
    }

    pub async fn handle_events(&mut self) {
        let (rows, cols) = self.config.grid_size;
        let (width, height) = screen_size();
        let mouse_wheel = mouse_wheel();
        let min_dim = width.min(height);
        let cell_width = min_dim / cols as f32;
        let cell_height = min_dim / rows as f32;

        let ctrl_down = is_key_down(KeyCode::LeftControl);
        let mouse_mult = if ctrl_down { 5.0 } else { 1.0 };
        self.mouse_info.scale = (self.mouse_info.scale + mouse_wheel.1 * mouse_mult).clamp(0.0, 100.0);

        let (mouse_down, value) = if is_mouse_button_down(MouseButton::Left) {
            (true, 1.0)
        } else if is_mouse_button_down(MouseButton::Right) {
            (true, -1.0)
        } else if is_mouse_button_down(MouseButton::Middle) {
            (true, 0.0)
        } else {
            (false, 0.0)
        };
        let size = (self.mouse_info.scale).round() as isize;

        if mouse_down {
            let mouse_pos = mouse_position();
            let col = ((mouse_pos.0 - (width - min_dim) / 2.0) / cell_width).floor() as usize;
            let row = ((mouse_pos.1 - (height - min_dim) / 2.0) / cell_height).floor() as usize;
            self.mouse_info.last_clicked_cell = Some((row, col));
            for dr in -size..=size {
                for dc in -size..=size {
                    let r = row as isize + dr;
                    let c = col as isize + dc;       
                    if r >= 0 && r < rows as isize && c >= 0 && c < cols as isize && dr * dr + dc * dc <= size * size{
                        for field in &mut self.fields {
                            field.height[(r as usize, c as usize)] = value;
                            field.velocity[(r as usize, c as usize)] = 0.0;
                        }
                    }
                }
            }
        }
    }

    pub async fn render(&mut self) {
        clear_background(BLACK);
        let (rows, cols) = self.config.grid_size;
        let (width, height) = screen_size();
        // Keep 1:1 aspect ratio
        let min_dim = width.min(height);
        let cell_width = min_dim / cols as f32;
        let cell_height = min_dim / rows as f32;
        let mut colors = vec![(0.0, 0.0, 0.0); self.config.grid_size.0 * self.config.grid_size.1];
        for (i, field) in self.fields.iter().enumerate() {
            let color = self.get_color(i);
            for row in 0..field.height.rows {
                for col in 0..field.height.cols {
                    let height_value = field.height[(row, col)].powf(2.0) as f32 * 255.0;
                    let idx = row * field.height.cols + col;
                    colors[idx].0 += color.r * height_value;
                    colors[idx].1 += color.g * height_value;
                    colors[idx].2 += color.b * height_value;
                }
            }
        }
        for row in 0..rows {
            for col in 0..cols {
                let idx = row * cols + col;
                let r = colors[idx].0.min(255.0) as u8;
                let g = colors[idx].1.min(255.0) as u8;
                let b = colors[idx].2.min(255.0) as u8;
                draw_rectangle(
                    (width - min_dim) / 2.0 + col as f32 * cell_width,
                    (height - min_dim) / 2.0 + row as f32 * cell_height,
                    cell_width,
                    cell_height,
                    Color::from_rgba(r, g, b, 255),
                );
            }
        }
        let fps = get_fps();
        let size = self.mouse_info.scale.round() as usize;
        let fps_str = format!("FPS: {}, Size: {}", fps, size);
        draw_rectangle(10.0, 10.0, fps_str.len() as f32 * 9.0 + 5.0, 30.0, Color::from_rgba(0, 0, 0, 150));
        draw_text(&fps_str, 15.0, 30.0, 20.0, WHITE);
        next_frame().await;
    }
}