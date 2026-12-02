use std::collections::HashSet;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut myset: HashSet<&str> = Default::default();
    let ins = input
        .lines()
        .map(|el| {
            myset.insert(el);
            el
        })
        .collect::<Vec<_>>();

    let mut res = myset
        .iter()
        .map(|&txt| {
            (
                ins.iter().filter(|&&elt| *elt == *txt).count(),
                u64::from_str_radix(txt, 10).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    res.sort_by_key(|elt| elt.0);

    let result: u64 =
        res.iter().rev().collect::<Vec<_>>()[0..3]
            .iter()
            .fold(1, |mut accresult, it| {
                let val = it.1;
                //let count = it.0;
                accresult = accresult * val;
                accresult
            });

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut myset: HashSet<&str> = Default::default();
    let ins = input
        .lines()
        .map(|el| {
            myset.insert(el);
            el
        })
        .collect::<Vec<_>>();

    let mut res = myset
        .iter()
        .map(|&txt| {
            (
                ins.iter().filter(|&&elt| *elt == *txt).count(),
                u64::from_str_radix(txt, 10).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    res.sort_by_key(|elt| elt.0);

    let result: u64 = res.iter().collect::<Vec<_>>()[0..3]
        .iter()
        .fold(1, |mut accresult, it| {
            let val = it.1;
            accresult = accresult * val;
            accresult
        });

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
