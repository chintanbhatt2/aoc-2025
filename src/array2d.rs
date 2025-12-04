use std::fmt::Display;

#[derive(Clone)]
pub struct Array2d<T> 
where T: Copy {
    data: Vec<Vec<T>>,
}

impl Array2d<char> {
    pub fn new(input: &str) -> Array2d<char> {
        let mut plan: Array2d<char> = Array2d { data: Vec::new()};
        for x in input.lines() {
            let line: Vec<char> = x.chars().collect();
            plan.data.push(line);
        }

        plan
    }
}

impl<T> Array2d<T> where T: Copy {
    pub fn center_window_slice(self, height: usize, width: usize) -> CenterWindow<T> {
        CenterWindow {height: height as isize, width: width as isize, data: self, current: CurrentWindowIndex { x: -1, y: 0 }}
    }  

    pub fn flatten(&self) -> std::iter::Flatten<std::slice::Iter<'_, Vec<T>>>{
        self.data.iter().flatten()
    } 

    pub fn empty() -> Array2d<T> {
        Array2d { data: Vec::new() }
    }

    pub fn get_center(&self) -> T {
        self.data[self.data.len()/2][self.data[self.data.len()/2].len()/2]
    }
}

impl Display for Array2d<char> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        for row in self.data.iter() { 
            for item in row {
                s.push_str(format!("{} ", item).as_str());
            }
            s.push('\n');
        }
        write!(f, "{}", s)
    }
}

impl Display for Array2d<Option<char>> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        for row in self.data.iter() { 
            for item in row {
                match item {
                    Some(i) => s.push_str(format!("{} ", i).as_str()),
                    None => s.push_str("☐ "),
                }
                
            }
            s.push('\n');
        }
        write!(f, "{}", s)
    }
}

impl<T> std::ops::Index<usize> for Array2d<T> where T: Copy {
    type Output = Vec<T>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl<T> std::ops::IndexMut<usize> for Array2d<T> where T: Copy {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}


// This takes the height from the center
// So height of 1, and width of 1 would look like 
// ...
// .x.
// ...
pub struct CenterWindow<T> where T: Copy {
    data: Array2d<T>,
    height: isize,
    width: isize,
    current: CurrentWindowIndex,
}

pub struct CurrentWindowIndex {
    x: isize,
    y: isize,
}

impl<T> CenterWindow<T> where T: Copy {
    pub fn change_current_value(&mut self, item: T){
        self.data[self.current.y as usize][self.current.x as usize] = item;
    }

    pub fn get_current_position(&self) -> CurrentWindowIndex
    {
        CurrentWindowIndex { x: self.current.x, y: self.current.y }
    }

    pub fn change_value_at_position(&mut self, item: T, index: CurrentWindowIndex) {
        self.data[index.y as usize][index.x as usize] = item;
    }

    pub fn reset(&mut self) {
        self.current.x = -1;
        self.current.y = 0;
    }

}


impl<'a, T> Iterator for CenterWindow<T> where T: Copy {
    type Item = Array2d<Option<T>>;

    fn next(&mut self) -> Option<Self::Item> {
        let data = &self.data.data;
        
        let data_len: isize = data.len().try_into().unwrap();

        
        if self.current.y >= data_len {
            return None;
        }

        self.current.x += 1;
        
        if self.current.x >= data[self.current.y as usize].len().try_into().unwrap() {
            self.current.x = 0;
            self.current.y += 1;
        }

        if self.current.y >= data_len {
            return None;
        }


        let mut slice: Array2d<Option<T>> = Array2d::empty();

        for y in (self.current.y - self.height)..=(self.current.y + self.height) {
            let mut local_row: Vec<Option<T>> = Vec::new();
            
            for x in (self.current.x - self.width)..=(self.current.x + self.width) {
                if y < 0 || y >= data_len {
                    local_row.push(None);
                    continue;
                }

                if x < 0 || x >= data[y as usize].len().try_into().unwrap() {
                    local_row.push(None);
                    continue;
                }

                local_row.push(Some(data[y as usize][x as usize]));
            } 
            slice.data.push(local_row);
        }




        Some(slice)


    }
}