advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u32> {
    let mut most_cmn_ids = [0; 3];
    let mut counter = std::collections::HashMap::new();

    input.lines().for_each(|l| {
        let id: u32 = l.parse().expect("invalid line");
        let count: i32 = {
            let count = counter.entry(id).or_default();
            *count += 1;
            *count
        };

        if most_cmn_ids[0] != id
            && most_cmn_ids[1] != id
            && most_cmn_ids[2] != id
            && (most_cmn_ids[0] == 0
                || counter
                    .get(&most_cmn_ids[0])
                    .is_some_and(|&val| val < count))
        {
            most_cmn_ids[0] = id;
        }

        most_cmn_ids.sort_unstable_by_key(|id| counter.get(id).unwrap_or(&-1));
    });

    Some(most_cmn_ids[0] * most_cmn_ids[1] * most_cmn_ids[2])
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut most_cmn_ids = [(i32::MAX, 0); 3];
    let mut counter = std::collections::HashMap::new();

    input.lines().for_each(|l| {
        let id: u32 = l.parse().expect("invalid line");
        *counter.entry(id).or_default() += 1;
    });

    counter.into_iter().for_each(|(id, count)| {
        if count < most_cmn_ids[2].0 {
            most_cmn_ids[2] = (count, id);

            most_cmn_ids.sort_unstable_by_key(|p| p.0);
        }
    });

    Some(most_cmn_ids[0].1 * most_cmn_ids[1].1 * most_cmn_ids[2].1)
}

#[cfg(not(feature = "test_lib"))]
#[cfg(test)]
mod tests {
    use super::*;
    advent_of_code::part!();

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_example(DAY, PART_ONE));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_example(DAY, PART_TWO));
        assert_eq!(result, Some(193050));
    }
}
