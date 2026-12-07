advent_of_code::solution!(3);
use std::collections::HashSet;
struct Board {
    v_elts: Vec<Option<(usize, usize)>>,
    //s_dists: HashSet<(Option<(usize, usize)>,Option<(usize, usize),u64)>,
    // length: usize,
}

fn has_elt(v_elts: &Vec<Option<(usize, usize)>>, x1: usize, y1: usize) -> bool {
    let elt = Some((x1, y1));
    v_elts.contains(&elt)
}
fn is_rectangle(
    v_elts: Vec<Option<(usize, usize)>>,
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
) -> bool {
    if (x1 - x2) * (y1 - y2) == 0 {
        false
    } else {
        has_elt(&v_elts, x1, y1)
            & has_elt(&v_elts, x1, y2)
            & has_elt(&v_elts, x2, y1)
            & has_elt(&v_elts, x2, y2)
    }
}
fn is_square(
    v_elts: &Vec<Option<(usize, usize)>>,
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
) -> bool {
    match (x1 - x2) == (y1 - y2) {
        true => is_rectangle(v_elts.to_vec(), x1, y1, x2, y2),
        false => false,
    }
}

fn get_vect(input: &str) -> Board {
    let mut v_elts = Vec::<Option<(usize, usize)>>::new();
    // let length = input.len();
    input.lines().enumerate().for_each(|(x, ss)| {
        let v_elts_r = ss
            .chars()
            .enumerate()
            .map(|(y, c)| match c {
                '#' => Some((x.clone(), y.clone())),
                _ => None,
            })
            .collect::<Vec<Option<(_, _)>>>();
        v_elts.extend(v_elts_r);
    });
    Board { v_elts }
}
pub fn part_one(input: &str) -> Option<u64> {
    let b = get_vect(input);
    // b.v_elts.into_iter().for_each(|elt| match elt {
    //     Some((x, y)) => println!("x {} y {}", x, y),
    //     None => (),
    // });
    let vv = b.v_elts;
    let count = vv.iter().fold(0, |mut count: u64, &elt| match elt {
        None => count,
        Some((x, y)) => {
            for i in 1..=usize::min(x, y) {
                match is_square(&vv, x.clone(), y.clone(), x - i, y - i) {
                    true => {
                        //println!("sq ({} {})-({} {})", x - i, y - i, x, y);
                        count = count + 1;
                    }
                    false => (),
                };
            }
            // count = count + l_count;
            count
        }
    });
    Some(count)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sub_functions() {
        let b = get_vect(&advent_of_code::template::read_file("examples", DAY));
        b.v_elts.iter().for_each(|elt| match elt {
            Some((x, y)) => println!("x {} y {}", x, y),
            None => (),
        });
        assert!(!is_square(&b.v_elts, 1, 2, 4, 4));
    }

    #[test]
    fn test_part_one() {
        //03 -> 1
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
        // 03-1 -> 2
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(2));
        // 03-2 -> 2
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2));
        // 03-3 -> 2
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(2));
        // 03-4 -> 5
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(5));
        // 03-5 -> 30
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
