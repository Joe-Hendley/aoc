#[derive(Clone)]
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

impl Dir {
    pub fn offset(&self) -> (i32, i32) {
        return match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        };
    }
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

pub fn new_from_nested_vecs<T: std::clone::Clone>(contents: Vec<Vec<T>>) -> Grid<T> {
    return Grid {
        height: contents.len(),
        width: contents[0].len(),
        contents: contents.iter().flatten().map(|i| i.to_owned()).collect(),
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

    //    fn filter<P>(self, predicate: P) -> Filter<Self, P>
    // where
    //     Self: Sized,
    //     P: FnMut(&Self::Item) -> bool,
    // {

    pub fn filtered_element_locations(&self, predicate: fn(&T) -> bool) -> Vec<(usize, usize)> {
        let mut coords = Vec::new();

        for y in 0..self.height() {
            for x in 0..self.width() {
                if predicate(self.element_at(x, y).unwrap()) {
                    coords.push((x, y))
                }
            }
        }

        return coords;
    }

    pub fn element_in_dir(&self, x0: usize, y0: usize, dir: Dir) -> Option<&T> {
        if (dir == Dir::Up && y0 == 0) || (dir == Dir::Left && x0 == 0) {
            return None;
        }

        let (dx, dy) = dir.offset();
        let (x, y) = ((x0 as i32 + dx) as usize, (y0 as i32 + dy) as usize);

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
