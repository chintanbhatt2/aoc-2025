advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {

    let mut sum: u64 = 0;
    for bank in input.lines() {
        let mut max_first = 0;
        let mut max_first_index = 0;
        for (index, battery) in bank.char_indices() {
            if index == bank.len() -1 {
                break;
            }
            let number = battery.to_digit(10).unwrap();
            if number > max_first {
                max_first = number;
                max_first_index = index;
            }
        }

        let mut max_second = 0;
        for battery in bank.chars().skip(max_first_index+1) {
            let number = battery.to_digit(10).unwrap();
            if number > max_second {
                max_second = number;
            }
        }

        sum += (max_first * 10 + max_second) as u64;



    }
    
    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    
    let mut sum: u64 = 0;

    let max_size = 12;

    for bank in input.lines() {
        
        let mut local_sum: u64 = 0;

        let mut max_first_index: usize = 0;
        for x in 0..max_size {

            let arr: Vec<(usize, char)> = bank.char_indices().skip(max_first_index).collect::<Vec<_>>().into_iter().rev().skip(max_size-x-1).rev().collect();
            let max = arr.iter().rev().max_by_key(|x| x.1).unwrap();
            max_first_index = max.0 + 1;
            let parsed = max.1.to_digit(10).unwrap();

            local_sum *= 10;
            local_sum += parsed as u64

        }
        




        sum += local_sum as u64;



    }
    
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(357));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3121910778619));
    }
}
