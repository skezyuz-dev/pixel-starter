use macroquad::prelude::*;
const W: f32 = 320.;
const H: f32 = 180.;
#[derive(Default)]
struct Game {
    x: i32,
    y: i32,
    score: i32,
}
impl Game {
    fn goal(&self) -> (i32, i32) {
        ((self.score * 11 + 17) % 30, (self.score * 7 + 8) % 14)
    }
    fn step(&mut self, dx: i32, dy: i32) {
        self.x = (self.x + dx).clamp(0, 29);
        self.y = (self.y + dy).clamp(0, 13);
        if (self.x, self.y) == self.goal() {
            self.score += 1;
        }
    }
}
fn config() -> Conf {
    Conf {
        window_title: "Signal Garden".into(),
        window_width: 960,
        window_height: 540,
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    let target = render_target(W as u32, H as u32);
    target.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0., 0., W, H));
    cam.render_target = Some(target.clone());
    let mut game = Game::default();
    let mut t = 0.;
    loop {
        if is_key_pressed(KeyCode::R) {
            game = Game::default();
        }
        t += get_frame_time().min(0.2);
        while t >= 0.08 {
            game.step(
                is_key_down(KeyCode::Right) as i32 - is_key_down(KeyCode::Left) as i32,
                is_key_down(KeyCode::Down) as i32 - is_key_down(KeyCode::Up) as i32,
            );
            t -= 0.08;
        }
        set_camera(&cam);
        clear_background(Color::from_hex(0x111329));
        draw_text(
            format!("SIGNAL GARDEN   /   {:03}       R RESET", game.score),
            10.,
            16.,
            13.,
            WHITE,
        );
        for i in 0..30 {
            for j in 0..14 {
                draw_rectangle(
                    (10 + i * 10) as f32,
                    (26 + j * 10) as f32,
                    9.,
                    9.,
                    Color::from_hex(if (i + j) % 2 == 0 { 0x202344 } else { 0x25294c }),
                );
            }
        }
        let (gx, gy) = game.goal();
        let (a, b) = ((10 + gx * 10) as f32, (26 + gy * 10) as f32);
        draw_rectangle(a + 3., b, 3., 9., GOLD);
        draw_rectangle(a, b + 3., 9., 3., GOLD);
        let (x, y) = ((10 + game.x * 10) as f32, (26 + game.y * 10) as f32);
        draw_rectangle(x, y + 2., 9., 7., Color::from_hex(0x53f1cf));
        for dx in [1., 6.] {
            draw_rectangle(x + dx, y, 2., 2., PINK);
            draw_rectangle(x + dx, y + 4., 2., 2., BLACK);
        }
        set_default_camera();
        clear_background(BLACK);
        let s = (screen_width() / W).min(screen_height() / H);
        let s = if s >= 1. { s.floor() } else { s };
        draw_texture_ex(
            &target.texture,
            ((screen_width() - W * s) / 2.).floor(),
            ((screen_height() - H * s) / 2.).floor(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(W * s, H * s)),
                flip_y: true,
                ..Default::default()
            },
        );
        next_frame().await;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walls() {
        let mut g = Game::default();
        g.step(-1, -1);
        assert_eq!((g.x, g.y), (0, 0));
        for _ in 0..40 {
            g.step(1, 1);
        }
        assert_eq!((g.x, g.y), (29, 13));
    }
    #[test]
    fn pickup() {
        let mut g = Game {
            x: 16,
            y: 8,
            score: 0,
        };
        g.step(1, 0);
        g.step(0, 0);
        assert_eq!(g.score, 1);
    }
}
