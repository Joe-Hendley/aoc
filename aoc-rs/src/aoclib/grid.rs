pub struct Grid<T> {
    height: usize,
    width: usize,
    contents: Vec<T>,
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
    pub fn insert(&mut self, x: usize, y: usize, value: T) {
        self.contents[x + (y * self.width)] = value
    }

    pub fn element_at(&self, x: usize, y: usize) -> &T {
        if x >= self.width {
            panic!("element_at x oob x:{} y:{}", x, y)
        }

        if y >= self.height {
            panic!("element_at y oob x:{} y:{}", x, y)
        }

        return &self.contents[x + (y * self.width)];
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
