use crate::value::{Cell, Color, Drawing};

// an empty cell: layout pads with these
const BLANK: Cell = Cell { ch: ' ', color: None };

// ---------------------------------------------------------------------------
// shapes (every cell uses the cell passed in: the current pen character and color)
// ---------------------------------------------------------------------------

// line(n): a horizontal line n wide
pub fn line(n: usize, c: Cell) -> Drawing {
    Drawing::new(vec![vec![c; n]])
}

// fill(w, h): a solid box
pub fn solid_box(w: usize, h: usize, c: Cell) -> Drawing {
    Drawing::new(vec![vec![c; w]; h])
}

// box(w, h): a hollow box (only the border is drawn)
pub fn hollow_box(w: usize, h: usize, c: Cell) -> Drawing {
    let mut rows = Vec::with_capacity(h);
    for y in 0..h {
        let edge_row = y == 0 || y + 1 == h;
        let row = (0..w)
            .map(|x| if edge_row || x == 0 || x + 1 == w { c } else { BLANK })
            .collect();
        rows.push(row);
    }
    Drawing::new(rows)
}

// tri(h): a centered triangle; row i (1-based) has 2i-1 characters.
// every row is padded to the full width (2h-1) so stacking and rows stay aligned
pub fn triangle(h: usize, c: Cell) -> Drawing {
    let width = 2 * h - 1;
    let mut rows = Vec::with_capacity(h);
    for i in 1..=h {
        let left = h - i;
        let mut row = vec![BLANK; left];
        row.extend(vec![c; 2 * i - 1]);
        row.resize(width, BLANK);
        rows.push(row);
    }
    Drawing::new(rows)
}

// disc(r): a filled circle. terminal cells are about twice as tall as wide, so the
// disc is 2r-1 rows tall and twice that many columns wide to look round
pub fn disc(r: usize, c: Cell) -> Drawing {
    let rows_n = 2 * r - 1;
    let cols_n = 2 * rows_n;
    let center_y = (r - 1) as f64;
    let limit = (r as f64 - 0.5).powi(2);
    let mut rows = Vec::with_capacity(rows_n);
    for y in 0..rows_n {
        let dy = y as f64 - center_y;
        let row = (0..cols_n)
            .map(|x| {
                let dx = (x as f64 + 0.5 - cols_n as f64 / 2.0) / 2.0;
                if dx * dx + dy * dy <= limit { c } else { BLANK }
            })
            .collect();
        rows.push(row);
    }
    Drawing::new(rows)
}

// pad(n): a blank shape n wide and one row tall (moves things sideways)
pub fn pad(n: usize) -> Drawing {
    Drawing::new(vec![vec![BLANK; n]])
}

// ---------------------------------------------------------------------------
// layout
// ---------------------------------------------------------------------------

// stacks drawings top to bottom, each one centered horizontally in the widest
pub fn stack_all(shapes: &[Drawing]) -> Drawing {
    let width = shapes.iter().map(|s| s.width()).max().unwrap_or(0);
    let mut rows = Vec::new();
    for shape in shapes {
        let left = (width - shape.width()) / 2;
        for row in &shape.rows {
            let mut out = vec![BLANK; left];
            out.extend(row.iter().copied());
            out.resize(width, BLANK);
            rows.push(out);
        }
    }
    Drawing::new(rows)
}

// puts a left of b, bottom-aligned, with two blank columns between them
pub fn row(a: &Drawing, b: &Drawing) -> Drawing {
    let height = a.height().max(b.height());
    let left = bottom_aligned(a, height);
    let right = bottom_aligned(b, height);
    let rows = left
        .into_iter()
        .zip(right)
        .map(|(mut l, r)| {
            l.extend([BLANK, BLANK]);
            l.extend(r);
            l
        })
        .collect();
    Drawing::new(rows)
}

// the drawing's rows padded to its own width, with blank rows added on top up to `height`
fn bottom_aligned(d: &Drawing, height: usize) -> Vec<Vec<Cell>> {
    let width = d.width();
    let mut rows = vec![vec![BLANK; width]; height - d.height()];
    for r in &d.rows {
        let mut padded = r.clone();
        padded.resize(width, BLANK);
        rows.push(padded);
    }
    rows
}

// ---------------------------------------------------------------------------
// output
// ---------------------------------------------------------------------------

// a drawing as text, one line per row. trailing blanks are trimmed; colors are
// written as ANSI escapes only when `colored` is true
pub fn to_text(d: &Drawing, colored: bool) -> String {
    let mut out = String::new();
    for row in &d.rows {
        let end = row.iter().rposition(|c| c.ch != ' ').map_or(0, |i| i + 1);
        let mut current: Option<Color> = None;
        for cell in &row[..end] {
            if colored && cell.color != current {
                match cell.color {
                    Some(color) => out.push_str(&color.ansi_code()),
                    None => out.push_str("\x1b[0m"),
                }
                current = cell.color;
            }
            out.push(cell.ch);
        }
        if colored && current.is_some() {
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c() -> Cell {
        Cell { ch: '#', color: None }
    }

    #[test]
    fn triangle_rows_have_odd_widths_and_are_centered() {
        let t = to_text(&triangle(3, c()), false);
        assert_eq!(t, "  #\n ###\n#####\n");
    }

    #[test]
    fn hollow_box_is_hollow() {
        assert_eq!(to_text(&hollow_box(4, 3, c()), false), "####\n#  #\n####\n");
        assert_eq!(to_text(&hollow_box(1, 2, c()), false), "#\n#\n");
    }

    #[test]
    fn stack_centers() {
        let s = stack_all(&[line(1, c()), line(5, c())]);
        assert_eq!(to_text(&s, false), "  #\n#####\n");
    }

    #[test]
    fn row_bottom_aligns_with_two_spaces() {
        let r = row(&solid_box(1, 1, c()), &solid_box(2, 2, c()));
        assert_eq!(to_text(&r, false), "   ##\n#  ##\n");
    }

    #[test]
    fn pad_moves_things_sideways() {
        let r = row(&pad(2), &line(1, c()));
        assert_eq!(to_text(&r, false), "    #\n");
    }

    #[test]
    fn disc_is_symmetric() {
        let d = to_text(&disc(2, c()), false);
        assert_eq!(d, " ####\n######\n ####\n");
    }
}