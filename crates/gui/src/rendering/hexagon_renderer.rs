use sdl3::pixels::Color;
use sdl3::rect::Point;
use sdl3::render::Canvas;
use sdl3::video::Window;

//constant used to calculate half the lenght of the side of a regular hexagon
const HALF_SQRT3: f32 = 0.866_025_4;

//constant used to calculate half the height of a regualar haxagon with a certain dx
const SQRT3: f32 = 1.732_050_8;

pub struct HexagonRenderer {}

impl HexagonRenderer {
    //return the coordinates of the vertices of the hexagon to draw
    pub fn vertices(center: (i32, i32), size: f32) -> [Point; 6] {
        let half_width = size * HALF_SQRT3;
        let half_height = size * 0.5;

        [
            Point::new(center.0, center.1 - size as i32),
            Point::new(center.0 + half_width as i32, center.1 - half_height as i32),
            Point::new(center.0 + half_width as i32, center.1 + half_height as i32),
            Point::new(center.0, center.1 + size as i32),
            Point::new(center.0 - half_width as i32, center.1 + half_height as i32),
            Point::new(center.0 - half_width as i32, center.1 - half_height as i32),
        ]
    }

    pub fn draw(
        canvas: &mut Canvas<Window>,
        center: (i32, i32),
        size: f32,
        fill: Color,
        border: Color,
    ) -> Result<(), String> {
        let vertices = Self::vertices(center, size);
        let half_width = size * HALF_SQRT3;

        canvas.set_draw_color(fill);

        for dx in -(half_width as i32)..=(half_width as i32) {
            let half_height = size - dx.abs() as f32 / SQRT3;

            canvas
                .draw_line(
                    Point::new(center.0 + dx, center.1 - half_height as i32),
                    Point::new(center.0 + dx, center.1 + half_height as i32),
                )
                .map_err(|error| error.to_string())?;
        }

        canvas.set_draw_color(border);

        for index in 0..6 {
            let next = (index + 1) % 6;

            canvas
                .draw_line(vertices[index], vertices[next])
                .map_err(|error| error.to_string())?;
        }

        Ok(())
    }
}
