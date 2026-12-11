use sdl3::pixels::Color;
use sdl3::render::Canvas;
use sdl3::video::Window;

use crate::rendering::colors::BACKGROUND;

pub struct Renderer {
    pub canvas: Canvas<Window>,
}

impl Renderer {
    pub fn new(canvas: Canvas<Window>) -> Self {
        Self { canvas }
    }

    pub fn clear(&mut self) {
        self.canvas.set_draw_color(BACKGROUND);
        self.canvas.clear();
    }

    pub fn present(&mut self) {
        self.canvas.present();
    }

    pub fn set_color(&mut self, color: Color) {
        self.canvas.set_draw_color(color);
    }
}
