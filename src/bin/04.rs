use advent_of_code::array2d::Array2d;


advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let a = Array2d::new(input);

    let mut slice = a.center_window_slice(1, 1);

    let mut count = 0;
    while let Some(window) = slice.next() {
        if window.get_center() == Some('@')
        && window.flatten().fold(0, |acc, x| if x.is_some_and(|x| x == '@') {acc + 1} else {acc})  <= 4 
        {
            count += 1;
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let a = Array2d::new(input);

    
    let mut sum = 0;
    let mut slice = a.center_window_slice(1, 1);
    loop {
        let mut count = 0;
        let mut positions = Vec::new();
        while let Some(window) = slice.next() {
            if window.get_center() == Some('@')
            && window.flatten().fold(0, |acc, x| if x.is_some_and(|x| x == '@') {acc + 1} else {acc})  <= 4 
            {
                count += 1;
                positions.push(slice.get_current_position());
            }
        }
        sum += count;
        if count == 0 {
            break;
        }

        for x in positions {
            slice.change_value_at_position('.', x);
        }

        slice.reset();
        
    } 


    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(13));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(43));
    }
}
