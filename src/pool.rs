use crate::particle::Vec2;

#[derive(Clone)]
pub struct Pool {
    pub width: u32,
    pub height: u32,
    pub grid: Vec<Vec2>,
    pub radius: u32,
    spacing: u32,
    window: (u32, u32),
}

impl Pool {
    pub fn new(width: u32, height: u32, radius: u32, spacing: u32, window: (u32, u32)) -> Self {
        Self {
            width,
            height,
            spacing,
            grid: Vec::new(),
            radius,
            window,
        }
    }

    pub fn generate_grid(&mut self) {
        let radius = self.radius;
        let width = self.width;
        let height = self.height;
        let window = self.window;
        let spacing = self.spacing;

        let cell_size = radius * 2 + spacing;

        let grid_cells_x = window.0 / cell_size;
        let grid_cells_y = window.1 / cell_size;

        let start_x = grid_cells_x.saturating_sub(width) / 2 * cell_size;
        let end_x = start_x + (cell_size * width);
        let start_y = grid_cells_y.saturating_sub(height) / 2 * cell_size;
        let end_y = start_y + (cell_size * height);

        let mut grid = Vec::new();
        for x in (start_x..end_x).step_by(cell_size as usize + (2 * spacing) as usize) {
            for y in (start_y..end_y).step_by(cell_size as usize + (2 * spacing) as usize) {
                grid.push(Vec2 {
                    x: (x + spacing) as f64,
                    y: (y + spacing) as f64,
                });
            }
        }

        self.grid = grid;
    }

    pub fn update_window(&mut self, window: (u32, u32)) {
        self.window = window;
        self.generate_grid();
    }
}
