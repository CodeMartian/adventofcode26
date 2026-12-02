use std::{cmp::Reverse, collections::HashMap, fs};

pub fn run() {
    let input = fs::read_to_string("resources/day_1/input.txt").unwrap();

    let input_nums: Vec<u64> = input.lines().map(|line| line.trim().parse().unwrap()).collect();

    let top_3 = top_3_ids(&input_nums);
    println!("Top 3 ids: {:?}", top_3);

    let bottom_3 = bottom_3_ids(&input_nums);
    println!("Bottom 3 ids: {:?}", bottom_3);
    
    let total_top: u64 = top_3.iter().product();
    let total_bottom: u64 = bottom_3.iter().product();

    println!("Top 3 multiplied by 3: {}", total_top);
    println!("Bottom 3 multiplied by 3: {}", total_bottom);
}

fn top_3_ids(input: &Vec<u64>) -> Vec<u64> {
    let mut ids: HashMap<u64, u64> = HashMap::new();

    for entry in input {
        if !ids.contains_key(&entry) {
            ids.insert(*entry, 1);
        }
        else {
            ids.entry(*entry).and_modify(|e| { *e += 1 });
        }
    }

    let mut pairs: Vec<(u64, u64)> = ids.into_iter().collect();

    pairs.sort_by_key(|&(_, x)| Reverse(x));

    pairs.into_iter().take(3).map(|(key, _)| key).collect::<Vec<u64>>()
}


fn bottom_3_ids(input: &Vec<u64>) -> Vec<u64> {
    let mut ids: HashMap<u64, u64> = HashMap::new();

    for entry in input {
        if !ids.contains_key(&entry) {
            ids.insert(*entry, 1);
        }
        else {
            ids.entry(*entry).and_modify(|e| { *e += 1 });
        }
    }

    let mut pairs: Vec<(u64, u64)> = ids.into_iter().collect();

    pairs.sort_by_key(|&(_, x)| x);

    pairs.into_iter().take(3).map(|(key, _)| key).collect::<Vec<u64>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_common_ids_are_returned() {
        let input = vec![1, 1, 2, 2, 3, 3, 4, 5, 6];

        let mut most_common = top_3_ids(&input);

        most_common.sort();

        let expected = vec![1,2,3];

        assert_eq!(most_common, expected);
    }

    #[test]
    fn least_common_ids_are_returned() {
        let input = vec![1, 1, 2, 2, 3, 3, 4, 5, 6];

        let mut most_common = bottom_3_ids(&input);

        most_common.sort();

        let expected = vec![4,5,6];

        assert_eq!(most_common, expected);
    }
}
