advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    
    let mut input = input.to_string();
    let mut sum: u64 = 0;
    for range in input.split_terminator(",") {
        let (start, end) = range.split_once("-").unwrap();
        let start = str::parse::<u64>(start).unwrap();
        let end = str::parse::<u64>(end).unwrap();

        for num in start..=end {
            let s_num = num.to_string();
            let (first, second) = s_num.split_at(s_num.len() /2);
            if first == second { 
                sum += num;
            }
        }

    }

    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    
    let mut input = input.to_string();
    let mut sum: u64 = 0;
    for range in input.split_terminator(",") {
        let (start, end) = range.split_once("-").unwrap();
        let start = str::parse::<u64>(start).unwrap();
        let end = str::parse::<u64>(end).unwrap();

        for num in start..=end {
            let s_num = num.to_string();
            for x in 1..s_num.len() {
                let (sub,_) = s_num.split_at(x);
                let mut s = s_num.clone();

                s = s.replace(sub, "");

                if s.is_empty() {
                    sum += num;
                    break;
                }
            }
        }

    }

    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1227775554));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4174379265));
    }
}
