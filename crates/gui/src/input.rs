use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::mouse::MouseButton;

#[derive(Debug, Default)]
pub struct InputState {
    pub running: bool,
    pub dragging: bool,
    pub last_mouse_position: (i32, i32),
    pub pan: (f32, f32),
    pub zoom: f32,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            running: true,
            dragging: false,
            last_mouse_position: (0, 0),
            pan: (0.0, 0.0),
            zoom: 1.0,
        }
    }

    pub fn handle_event(&mut self, event: &Event) {
        match event {
            Event::Quit { .. } => self.running = false,

            Event::KeyDown {
                keycode: Some(Keycode::Escape),
                ..
            } => self.running = false,

            Event::MouseButtonDown {
                mouse_btn: MouseButton::Right,
                x,
                y,
                ..
            } => {
                self.dragging = true;
                self.last_mouse_position = (*x as i32, *y as i32);
            }

            Event::MouseButtonUp {
                mouse_btn: MouseButton::Right,
                ..
            } => {
                self.dragging = false;
            }

            Event::MouseMotion { x, y, .. } if self.dragging => {
                let current = (*x as i32, *y as i32);

                self.pan.0 += (current.0 - self.last_mouse_position.0) as f32;
                self.pan.1 += (current.1 - self.last_mouse_position.1) as f32;

                self.last_mouse_position = current;
            }

            Event::MouseWheel { y, .. } => {
                self.zoom *= if *y > 0.0 { 1.1 } else { 0.9 };
                self.zoom = self.zoom.clamp(0.2, 5.0);
            }

            _ => {}
        }
    }
}
