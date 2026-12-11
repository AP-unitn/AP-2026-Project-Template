use geometry::{Cell, Direction, Map, Terrain};

use crate::input::InputState;
use crate::rendering::colors;
use crate::rendering::hexagon_renderer::HexagonRenderer;
use crate::rendering::renderer::Renderer;

use clions_ship::magi_system::path_finding::MovementStep;

use sdl3::pixels::Color;
use sdl3::rect::Point;

const HEX_SIZE: f32 = 24.0;
const SQRT_3: f32 = 1.732_050_8;

pub struct MapView {
    input: InputState,
    renderer: Renderer,
    event_pump: sdl3::EventPump,
    hex_size: f32,
}

impl MapView {
    pub fn new() -> Result<Self, String> {
        //initialize sdl3
        let sdl = sdl3::init().map_err(|error| error.to_string())?;
        let video = sdl.video().map_err(|error| error.to_string())?;

        //create window
        let window = video
            .window("Clions - Map Viewer", 1280, 800)
            .position_centered()
            .resizable()
            .build()
            .map_err(|error| error.to_string())?;

        let canvas = window.into_canvas();

        let event_pump = sdl.event_pump().map_err(|error| error.to_string())?;

        Ok(Self {
            input: InputState::new(),
            renderer: Renderer::new(canvas),
            event_pump,
            hex_size: HEX_SIZE,
        })
    }

    pub fn run(&mut self, map: &impl Map) -> Result<(), String> {
        while self.input.running {
            for event in self.event_pump.poll_iter() {
                self.input.handle_event(&event);
            }

            self.renderer.clear();

            self.draw_map(map)?;

            self.renderer.present();
        }

        Ok(())
    }

    fn draw_map(&mut self, map: &impl Map) -> Result<(), String> {
        let (width, height) = self.renderer.canvas.output_size().map_err(|error| error.to_string())?;

        let center_x = width as f32 / 2.0 + self.input.pan.0;
        let center_y = height as f32 / 2.0 + self.input.pan.1;

        let size = self.hex_size * self.input.zoom;

        for cell in (geometry::Cell { q: 0, r: 0 }).disc(map.radius()) {
            let terrain = match map.terrain(cell) {
                Some(terrain) => terrain,
                None => continue,
            };

            // Flat-top axial coordinates.
            let world_x = size * SQRT_3 * (cell.q as f32 + cell.r as f32 * 0.5);
            let world_y = size * 1.5 * cell.r as f32;
            let screen_center = ((center_x + world_x) as i32, (center_y + world_y) as i32);

            let fill = match terrain {
                Terrain::Island(_) => colors::ISLAND,
                Terrain::Rock => colors::ROCK,
                Terrain::Cliff => colors::CLIFF,
                Terrain::Clear => colors::CLEAR,
            };

            HexagonRenderer::draw(&mut self.renderer.canvas, screen_center, size, fill, colors::GRID)?;
        }

        Ok(())
    }

    pub fn draw_path(&mut self, map: &impl Map, path: &[MovementStep]) -> Result<(), String> {
        self.input.running = true;

        while self.input.running {
            for event in self.event_pump.poll_iter() {
                self.input.handle_event(&event);
            }

            if !self.input.running {
                break;
            }

            self.renderer.clear();
            self.draw_map(map)?;
            self.draw_path_overlay(path)?;
            self.renderer.present();
        }

        Ok(())
    }

    fn get_center_ccordinates_of_cell(&self, cell: Cell) -> Result<Point, String> {
        let (width, height) = self.renderer.canvas.output_size().map_err(|error| error.to_string())?;

        let size = self.hex_size * self.input.zoom;

        let center_x = width as f32 / 2.0 + self.input.pan.0;
        let center_y = height as f32 / 2.0 + self.input.pan.1;

        let world_x = size * SQRT_3 * (cell.q as f32 + cell.r as f32 * 0.5);

        let world_y = size * 1.5 * cell.r as f32;

        Ok(Point::new((center_x + world_x) as i32, (center_y + world_y) as i32))
    }

    fn draw_path_overlay(&mut self, path: &[MovementStep]) -> Result<(), String> {
        if path.is_empty() {
            return Ok(());
        }

        let red = Color::RGB(255, 0, 0);
        let black = Color::RGB(0, 0, 0);
        let green = Color::RGB(0, 255, 0);
        let purple = Color::RGB(160, 32, 240);

        for step in path {
            let current = self.get_center_ccordinates_of_cell(step.current_cell)?;
            let next = self.get_center_ccordinates_of_cell(step.next_cell)?;

            self.draw_thick_line((current.x, current.y), (next.x, next.y), red, 4)?;

            self.draw_wind_arrow((current.x, current.y), step.next_wind_direction, black)?;
        }

        let start = self.get_center_ccordinates_of_cell(path[0].current_cell)?;
        let target = self.get_center_ccordinates_of_cell(path[path.len() - 1].next_cell)?;

        self.draw_marker(start, green, 7)?;
        self.draw_marker(target, purple, 7)?;

        Ok(())
    }

    fn draw_wind_arrow(&mut self, center: (i32, i32), direction: Direction, color: Color) -> Result<(), String> {
        let (dx, dy) = match direction {
            Direction::East => (1.0, 0.0),
            Direction::NorthEast => (0.5, -0.866),
            Direction::NorthWest => (-0.5, -0.866),
            Direction::West => (-1.0, 0.0),
            Direction::SouthWest => (-0.5, 0.866),
            Direction::SouthEast => (0.5, 0.866),
        };

        let size = self.hex_size * self.input.zoom;
        let length = size * 0.55;

        let end = (center.0 as f32 + dx * length, center.1 as f32 + dy * length);

        let angle = dy.atan2(dx);
        let head_length = size * 0.22;
        let head_angle = 0.65;

        let left = (
            end.0 - head_length * (angle - head_angle).cos(),
            end.1 - head_length * (angle - head_angle).sin(),
        );

        let right = (
            end.0 - head_length * (angle + head_angle).cos(),
            end.1 - head_length * (angle + head_angle).sin(),
        );

        self.draw_thick_line(center, (end.0 as i32, end.1 as i32), color, 3)?;

        self.draw_thick_line((end.0 as i32, end.1 as i32), (left.0 as i32, left.1 as i32), color, 3)?;

        self.draw_thick_line((end.0 as i32, end.1 as i32), (right.0 as i32, right.1 as i32), color, 3)?;

        Ok(())
    }

    fn draw_thick_line(
        &mut self,
        start: (i32, i32),
        end: (i32, i32),
        color: Color,
        thickness: i32,
    ) -> Result<(), String> {
        let dx = (end.0 - start.0) as f32;
        let dy = (end.1 - start.1) as f32;

        let length = (dx * dx + dy * dy).sqrt();

        if length == 0.0 {
            return Ok(());
        }

        let perpendicular = (-dy / length, dx / length);

        self.renderer.canvas.set_draw_color(color);

        for offset in -(thickness / 2)..=(thickness / 2) {
            let ox = (perpendicular.0 * offset as f32).round() as i32;
            let oy = (perpendicular.1 * offset as f32).round() as i32;

            self.renderer
                .canvas
                .draw_line(
                    Point::new(start.0 + ox, start.1 + oy),
                    Point::new(end.0 + ox, end.1 + oy),
                )
                .map_err(|error| error.to_string())?;
        }

        Ok(())
    }

    fn draw_marker(&mut self, center: Point, color: Color, radius: i32) -> Result<(), String> {
        self.renderer.canvas.set_draw_color(color);

        for dy in -radius..=radius {
            let dx = ((radius * radius - dy * dy) as f32).sqrt() as i32;

            self.renderer
                .canvas
                .draw_line(
                    Point::new(center.x - dx, center.y + dy),
                    Point::new(center.x + dx, center.y + dy),
                )
                .map_err(|error| error.to_string())?;
        }

        Ok(())
    }
}

#[cfg(test)]

mod tests {

    use super::*;
    use clions_ship::magi_system::path_finding::*;

    #[test]
    fn test_map_view() {
        let mut view = match MapView::new() {
            Ok(view) => view,
            Err(error) => {
                println!("Unable to create MapView: {error}");
                return;
            }
        };

        let map = generate_test_map(12);

        let paths = clions_ship::magi_system::path_finding::test_find_path(&map);

        for path in paths {
            let res = view.draw_path(&map, &path);

            if res.is_err() {
                println!("{}", res.err().unwrap());
            }
        }
    }
}
