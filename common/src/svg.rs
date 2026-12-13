use std::fmt::Write;
use std::fs;
use std::io;
use std::path::Path;

/// Implementeer deze trait op je eigen richtings-enum (zoals `Position` of `Direction`)
/// zodat `SvgCell` direct weet welke kant elke richting op wijst.
pub trait GridDirections: Copy {
    const UP: Self;
    const RIGHT: Self;
    const DOWN: Self;
    const LEFT: Self;

    const ALL: [Self; 4] = [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];

    fn to_index(self) -> usize;
}

#[derive(Clone, Debug)]
pub struct SvgCell {
    /// Optionele vulkleur voor het hokje (bijv. Some("#45475a")).
    pub fill: Option<&'static str>,
    /// Dekking van de vulkleur (0.0 ..= 1.0). Standaard 1.0.
    pub fill_opacity: f32,
    /// Verbindingslijnen vanuit het midden naar [Up, Right, Down, Left].
    pub connections: [bool; 4],
    /// Optionele afwijkende lijnkleur.
    pub stroke: Option<&'static str>,
}

impl Default for SvgCell {
    fn default() -> Self {
        Self::empty()
    }
}

impl SvgCell {
    pub const fn empty() -> Self {
        Self {
            fill: None,
            fill_opacity: 1.0,
            connections: [false; 4],
            stroke: None,
        }
    }

    pub const fn filled(color: &'static str, opacity: f32) -> Self {
        Self {
            fill: Some(color),
            fill_opacity: opacity,
            connections: [false; 4],
            stroke: None,
        }
    }

    /// Bouwt een cel met lijnen op basis van elk willekeurig type dat `GridDirections` implementeert.
    pub fn from_directions<D, F>(mut connects: F) -> Self
    where
        D: GridDirections,
        F: FnMut(D) -> bool,
    {
        let mut connections = [false; 4];
        for dir in D::ALL {
            connections[dir.to_index()] = connects(dir);
        }

        Self {
            fill: None,
            fill_opacity: 1.0,
            connections,
            stroke: None,
        }
    }

    /// Optionele builder-helper om ook een achtergrondkleur toe te voegen aan een lijn-cel.
    pub const fn with_fill(mut self, color: &'static str, opacity: f32) -> Self {
        self.fill = Some(color);
        self.fill_opacity = opacity;
        self
    }

    /// Optionele builder-helper voor een eigen lijnkleur op deze cel.
    pub const fn with_stroke(mut self, color: &'static str) -> Self {
        self.stroke = Some(color);
        self
    }
}

pub struct SvgGrid {
    width: usize,
    height: usize,
    cell_size: usize,
    background: &'static str,
    default_stroke: &'static str,
    subgrid_step: Option<usize>,
    cells: Vec<Vec<SvgCell>>,
}

impl SvgGrid {
    pub fn new(width: usize, height: usize, cell_size: usize) -> Self {
        Self {
            width,
            height,
            cell_size,
            background: "#1e1e2e",
            default_stroke: "#a6e3a1",
            subgrid_step: None,
            cells: vec![vec![SvgCell::empty(); width]; height],
        }
    }

    pub const fn with_subgrid(mut self, step: usize) -> Self {
        self.subgrid_step = Some(step);
        self
    }

    pub fn set(&mut self, row: usize, col: usize, cell: SvgCell) {
        self.cells[row][col] = cell;
    }

    pub fn render(&self) -> String {
        let px_width = self.width * self.cell_size;
        let px_height = self.height * self.cell_size;
        let half = self.cell_size / 2;
        let stroke_width = (self.cell_size / 4).max(2);

        let mut svg = String::with_capacity(px_width * px_height / 2);
        let _ = writeln!(
            svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{px_width}" height="{px_height}" viewBox="0 0 {px_width} {px_height}">"#
        );
        let _ = writeln!(
            svg,
            r#"  <rect width="100%" height="100%" fill="{}"/>"#,
            self.background
        );

        for (row, row_cells) in self.cells.iter().enumerate() {
            for (col, cell) in row_cells.iter().enumerate() {
                let x = col * self.cell_size;
                let y = row * self.cell_size;
                let cx = x + half;
                let cy = y + half;

                if let Some(fill) = cell.fill {
                    let _ = writeln!(
                        svg,
                        r#"  <rect x="{x}" y="{y}" width="{}" height="{}" fill="{fill}" fill-opacity="{}"/>"#,
                        self.cell_size, self.cell_size, cell.fill_opacity
                    );
                }

                let stroke_color = cell.stroke.unwrap_or(self.default_stroke);
                let endpoints = [
                    (cx, y),                  // 0: Up
                    (x + self.cell_size, cy), // 1: Right
                    (cx, y + self.cell_size), // 2: Down
                    (x, cy),                  // 3: Left
                ];

                for (idx, &(ex, ey)) in endpoints.iter().enumerate() {
                    if cell.connections[idx] {
                        let _ = writeln!(
                            svg,
                            r#"  <line x1="{cx}" y1="{cy}" x2="{ex}" y2="{ey}" stroke="{stroke_color}" stroke-width="{stroke_width}" stroke-linecap="round"/>"#
                        );
                    }
                }
            }
        }

        if let Some(step) = self.subgrid_step
            && step > 0
        {
            for col in (step..self.width).step_by(step) {
                let pos = col * self.cell_size;
                let _ = writeln!(
                    svg,
                    r##"  <line x1="{pos}" y1="0" x2="{pos}" y2="{px_height}" stroke="#6c7086" stroke-width="0.75" stroke-opacity="0.6"/>"##
                );
            }
            for row in (step..self.height).step_by(step) {
                let pos = row * self.cell_size;
                let _ = writeln!(
                    svg,
                    r##"  <line x1="0" y1="{pos}" x2="{px_width}" y2="{pos}" stroke="#6c7086" stroke-width="0.75" stroke-opacity="0.6"/>"##
                );
            }
        }

        svg.push_str("</svg>\n");
        svg
    }

    pub fn save_to_file(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.render())
    }
}