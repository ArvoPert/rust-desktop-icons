use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl Align {
    pub const ALL: [Align; 3] = [Align::Left, Align::Center, Align::Right];

    pub fn mirrored(self) -> Align {
        match self {
            Align::Left => Align::Right,
            Align::Center => Align::Center,
            Align::Right => Align::Left,
        }
    }
}

pub fn cols(w: i32, cell: i32) -> i32 {
    (w / cell.max(1)).max(1)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    pub w: i32,
    pub cell: i32,
    pub cw: i32,
    pub n: usize,
    pub align: Align,
    pub slots: Option<std::sync::Arc<[(i32, i32)]>>,
}

impl Flow {
    pub fn cols(&self) -> i32 {
        cols(self.w, self.cw)
    }

    fn row_len(&self, row: i32) -> i32 {
        let c = cols(self.w, self.cw);
        (self.n as i32 - row * c).clamp(0, c)
    }

    fn start(&self, row: i32) -> i32 {
        let free = self.w - self.row_len(row) * self.cw;
        (match self.align {
            Align::Left => 0,
            Align::Center => free / 2,
            Align::Right => free,
        })
        .max(0)
    }

    pub fn origin(&self, i: usize) -> (i32, i32) {
        if let Some((c, r)) = self.slots.as_ref().and_then(|s| s.get(i).copied()) {
            return (c * self.cw, r * self.cell);
        }
        let (c, i) = (cols(self.w, self.cw), i as i32);
        (self.start(i / c) + i % c * self.cw, i / c * self.cell)
    }

    pub fn slot_at(&self, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        (x >= 0 && y >= 0).then(|| (x / self.cw.max(1), y / self.cell.max(1))).filter(|&(c, _)| c < self.cols())
    }

    pub fn index_at(&self, (x, y): (i32, i32)) -> Option<usize> {
        if let Some(s) = &self.slots {
            let at = self.slot_at((x, y))?;
            return s.iter().position(|&p| p == at);
        }
        let row = (y >= 0).then_some(y / self.cell)?;
        let x = x - self.start(row);
        let col = (x >= 0).then_some(x / self.cw.max(1)).filter(|&c| c < self.row_len(row))?;
        Some((row * cols(self.w, self.cw) + col) as usize)
    }

    /// Item count of an equivalent sequential grid with the same number of rows.
    pub fn span_n(&self) -> usize {
        match self.slots.as_deref() {
            Some(s) if !s.is_empty() => (s.iter().map(|p| p.1).max().unwrap_or(0) * self.cols() + 1) as usize,
            _ => self.n,
        }
    }

    pub fn last_row(&self) -> Vec<usize> {
        match self.slots.as_deref() {
            Some(s) => {
                let bottom = s.iter().map(|p| p.1).max().unwrap_or(0);
                (0..s.len()).filter(|&i| s[i].1 == bottom).collect()
            }
            None => last_row(self.n, cols(self.w, self.cw) * self.cell, self.cell).collect(),
        }
    }

    pub fn used_cols(&self) -> usize {
        match self.slots.as_deref() {
            Some(s) => s.iter().map(|p| p.0 + 1).max().unwrap_or(0) as usize,
            None => self.n.min(self.cols() as usize),
        }
    }

    pub fn in_rect(&self, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> Vec<usize> {
        self.in_rect_sized((x0, y0, x1, y1), (self.cw, self.cell))
    }

    pub fn in_rect_sized(&self, (x0, y0, x1, y1): (i32, i32, i32, i32), (width, height): (i32, i32)) -> Vec<usize> {
        let (l, r, t, b) = (x0.min(x1), x0.max(x1), y0.min(y1), y0.max(y1));
        (0..self.n)
            .filter(|&i| {
                let (x, y) = self.origin(i);
                x < r && x + width > l && y < b && y + height > t
            })
            .collect()
    }
}

fn rows(n: usize, w: i32, cell: i32) -> i32 {
    (n as i32 + cols(w, cell) - 1) / cols(w, cell)
}

pub fn last_row(n: usize, w: i32, cell: i32) -> std::ops::Range<usize> {
    ((rows(n, w, cell) - 1).max(0) * cols(w, cell)) as usize..n
}

pub fn extent(n: usize, w: i32, cell: i32, tail: i32) -> i32 {
    (rows(n, w, cell).max(1) - 1) * cell + tail
}

pub fn max_scroll(n: usize, w: i32, h: i32, cell: i32, (tail, margin): (i32, i32)) -> i32 {
    if n == 0 || extent(n, w, cell, tail - margin) <= h { 0 } else { (extent(n, w, cell, tail) - h).max(0) }
}

pub fn floored(keep: bool, floor: &mut i32, fit: i32) -> i32 {
    *floor = if keep { (*floor).max(fit) } else { 0 };
    (*floor).max(fit)
}

pub fn fit(n: usize, w: i32, (cell, tail): (i32, i32), chrome: i32, (min, max): (i32, i32)) -> i32 {
    (chrome + extent(n, w, cell, tail)).clamp(min, max.max(min))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Page(i32),
}

pub fn step(n: usize, cols: i32, at: Option<usize>, m: Move, (flip_x, flip_y): (bool, bool)) -> Option<usize> {
    let last = n.checked_sub(1)? as i32;
    let Some(i) = at.map(|i| i.min(last as usize) as i32) else { return Some(0) };
    let cols = cols.max(1);
    let m = match m {
        Move::Left if flip_x => Move::Right,
        Move::Right if flip_x => Move::Left,
        Move::Up if flip_y => Move::Down,
        Move::Down if flip_y => Move::Up,
        Move::Page(r) if flip_y => Move::Page(-r),
        m => m,
    };
    let to = match m {
        Move::Left => i - 1,
        Move::Right => i + 1,
        Move::Up if i >= cols => i - cols,
        Move::Up => i,
        Move::Down if i + cols <= last => i + cols,
        Move::Down if i / cols < last / cols => last,
        Move::Down => i,
        Move::Home => 0,
        Move::End => last,
        Move::Page(r) => i + r * cols,
    };
    Some(to.clamp(0, last) as usize)
}

pub fn split(w: i32, n: usize, x: i32) -> Option<usize> {
    let n = n.max(1) as i32;
    (0..w).contains(&x).then(|| (x * n / w.max(1)) as usize)
}

/// Resolves free-grid cells: wanted cells inside `cols` are kept when unique, the rest fill the first empty cells row by row.
pub fn place(cols: i32, wanted: &[Option<(i32, i32)>]) -> Vec<(i32, i32)> {
    let cols = cols.max(1);
    let mut taken = std::collections::HashSet::new();
    let mut out: Vec<Option<(i32, i32)>> =
        wanted.iter().map(|w| w.filter(|&(c, r)| (0..cols).contains(&c) && r >= 0 && taken.insert((c, r)))).collect();
    let mut next = 0;
    for p in out.iter_mut().filter(|p| p.is_none()) {
        while taken.contains(&(next % cols, next / cols)) {
            next += 1;
        }
        taken.insert((next % cols, next / cols));
        *p = Some((next % cols, next / cols));
    }
    out.into_iter().flatten().collect()
}

/// Moves `moved` items so the first lands on `target`; a displaced item takes the first moved item's old cell.
pub fn drop_at(pos: &[(i32, i32)], moved: &[usize], target: (i32, i32), cols: i32) -> Vec<(i32, i32)> {
    let cols = cols.max(1);
    let mut out = pos.to_vec();
    let Some(&lead) = moved.iter().find(|&&i| i < pos.len()) else { return out };
    let still = |p: (i32, i32), out: &[(i32, i32)]| (0..out.len()).find(|i| !moved.contains(i) && out[*i] == p);
    if let Some(other) = still(target, &out) {
        out[other] = pos[lead];
    }
    let mut cell = target.1 * cols + target.0;
    for &i in moved.iter().filter(|&&i| i < pos.len()) {
        while still((cell % cols, cell / cols), &out).is_some() {
            cell += 1;
        }
        out[i] = (cell % cols, cell / cols);
        cell += 1;
    }
    out
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;
