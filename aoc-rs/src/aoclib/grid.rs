pub struct Grid<T> {
    height: usize,
    width: usize,
    contents: Vec<T>,
}

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

pub fn dirs() -> [Dir; 4] {
    return [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
}

pub fn new_empty_grid<T: std::clone::Clone>(height: usize, width: usize, default: T) -> Grid<T> {
    return Grid {
        height: height,
        width: width,
        contents: vec![default; height * width],
    };
}

pub fn new_from_string(contents: String) -> Grid<char> {
    let split: Vec<&str> = contents.lines().collect();

    return Grid {
        height: split.len(),
        width: split[0].len(),
        contents: split.join("").chars().collect(),
    };
}

impl<T> Grid<T> {
    pub fn insert(&mut self, x: usize, y: usize, value: T) -> Result<(), ()> {
        if x > self.width || y > self.height {
            return Err(());
        }
        self.contents[x + (y * self.width)] = value;

        return Ok(());
    }

    pub fn element_at(&self, x: usize, y: usize) -> Option<&T> {
        if x > self.width || y > self.height {
            return None;
        }

        return Some(&self.contents[x + (y * self.width)]);
    }

    pub fn element_in_dir(&self, x0: usize, y0: usize, dir: Dir) -> Option<&T> {
        if (dir == Dir::Up && y0 == 0) || (dir == Dir::Left && x0 == 0) {
            return None;
        }

        let (x, y) = match dir {
            Dir::Up => (x0, y0 - 1),
            Dir::Down => (x0, y0 + 1),
            Dir::Left => (x0 - 1, y0),
            Dir::Right => (x0 + 1, y0),
        };

        if x >= self.width || y >= self.height {
            return None;
        }

        return Some(&self.contents[x + (y * self.width)]);
    }

    pub fn width(&self) -> usize {
        return self.width;
    }

    pub fn height(&self) -> usize {
        return self.height;
    }

    // fn to_string(&self) -> String {
    //     let mut lines: Vec<String> = Vec::new();
    //     for y in 0..self.height() {
    //         let mut line = Vec::new();
    //         for x in 0..self.width() {
    //             line.push(format!("[{}]", self.element_at(x, y)))
    //         }
    //         lines.push(line.join(" "));
    //     }

    //     return lines.join("\n");
    // }
}

impl Grid<char> {
    pub fn to_string(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        for y in 0..self.height() {
            let mut line = Vec::new();
            for x in 0..self.width() {
                line.push(format!("{}", self.element_at(x, y).unwrap()))
            }
            lines.push(line.join(""));
        }

        return lines.join("\n");
    }
}
