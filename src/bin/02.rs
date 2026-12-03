advent_of_code::solution!(2);

fn get_idx(cc: char) -> Option<u64> {
    let res = match cc {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    };
    res
}

fn get_idx2(cc: char) -> Option<u64> {
    let res = match cc {
        'r' => Some(6),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    };
    res
}

fn get_final_pos(instructions: Vec<char>) -> u64 {
    let final_pos = instructions.iter().fold(0, |mut pos: u64, cc| {
        let mod_pos = pos % 6;
        let idx = get_idx(cc.clone()).unwrap();
        pos = match idx > mod_pos {
            true => {
                pos = pos + (idx - mod_pos);
                pos
            } // cas dans les prochains.
            false => {
                pos = pos + (6 - mod_pos) + idx;
                pos
            }
        };
        pos
    });
    final_pos
}

pub fn part_one(input: &str) -> Option<u64> {
    let instructions = input.chars().collect::<Vec<char>>();
    let final_pos = get_final_pos(instructions);

    Some(final_pos)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut instructions = input.chars().collect::<Vec<char>>();
    // sort instructions

    instructions.sort_by(|ca, cb| get_idx2(*cb).unwrap().cmp(&get_idx2(*ca).unwrap()));
    //instructions.iter().for_each(|elt| println!("c:{} ", elt));
    let final_pos = get_final_pos(instructions);

    Some(final_pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(30));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(33));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(55));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(103));
    }
}
