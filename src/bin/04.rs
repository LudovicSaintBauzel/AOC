advent_of_code::solution!(4);
//use combinations::Combinations;
use core::str;
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    ops::ControlFlow::Break,
};

fn combi_chars(hs: HashSet<char>, n: usize) -> HashMap<String, i32> {
    let mut hm: HashMap<String, i32> = HashMap::new();
    let mut vv = vec![String::new()];
    // let vv = hs.iter().map(|c| format!("{c}")).collect::<Vec<String>>();
    // for ss in &vv {
    //     let s = ss.chars().cycle().take(n).collect(); //.chars().cycle().take(n).collect();
    //     hm.entry(s).or_insert(1i32);
    // }
    for count in 1..=n {
        // println!("Count : {count}");
        vv = vv
            .iter()
            .flat_map(|prefix| hs.iter().map(move |&c| format!("{prefix}{c}")))
            .collect::<Vec<String>>();
        //println!("ln vv {}", vv.len());
        for ss in &vv {
            let s = ss.chars().cycle().take(n).collect();
            // println!("{ss}->{s}");
            hm.entry(s).or_insert((count) as i32);
        }
        // for (k, v) in &hm {
        //     println!("{k} - {v}");
        // }
    }
    hm
}

fn get_all_combi_n(ins: &str) -> HashMap<String, i32> {
    let possibles = ins
        .chars()
        .filter(|&c| c == 'r' || c == 'v' || c == 'g' || c == 'b' || c == 'y' || c == 'o')
        .collect::<HashSet<_>>();
    // println!("Len vc : {}", possibles.len());
    // println!("Len ins : {}", ins.len());
    let res = combi_chars(possibles, ins.len());
    //join_str_combi(ins, possibles);
    res
}

pub fn part_one(input: &str) -> Option<u64> {
    let v_in = input.lines().collect::<Vec<_>>();
    let mut res: u64 = 0;
    for ins in v_in {
        println!("{ins}");

        let elts = get_all_combi_n(&ins);
        let s_re = ins
            .chars()
            .map(|c| match c {
                '?' => '.',
                _ => c,
            })
            .collect::<String>();
        let re = Regex::new(&s_re).unwrap();
        let v_min_re = elts
            .into_iter()
            .filter(|elt| re.is_match(&elt.0))
            .map(|elt| elt.1)
            .collect::<Vec<_>>();
        // for mn in &v_min_re {
        //     println!("m : {mn}");
        // }
        let mymin = v_min_re.into_iter().min().unwrap_or(1) as u64;
        println!("min : {mymin}");
        res = res + mymin;
    }
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let v_in = input.chars().collect::<String>();
    let ins = v_in.replace('\n', "");
    println!("{ins}");

    // let elts = get_all_combi_n(&ins);
    // let s_re = ins
    //     .chars()
    //     .map(|c| match c {
    //         '?' => '.',
    //         _ => c,
    //     })
    //     .collect::<String>();
    // let re = Regex::new(&s_re).unwrap();
    // let v_min_re = elts
    //     .into_iter()
    //     .filter(|elt| re.is_match(&elt.0))
    //     .map(|elt| elt.1)
    //     .collect::<Vec<_>>();
    // // for mn in &v_min_re {
    // //     println!("m : {mn}");
    // // }
    // let mymin = v_min_re.into_iter().min().unwrap_or(1) as u64;
    // println!("min : {mymin}");

    // Some(mymin)

    // unique = set()
    let mut unique = HashSet::<char>::new();
    // hashmap = {}
    let mut hashmap = HashMap::<usize, char>::new();

    // for i, char in enumerate(data):
    // 	if char == '?': continue
    // 	unique.add(char)
    // 	hashmap[i] = char

    ins.char_indices().for_each(|(i, cc)| {
        if cc == 'r' || cc == 'v' || cc == 'g' || cc == 'b' || cc == 'y' || cc == 'o' {
            unique.insert(cc);
            hashmap.insert(i, cc);
        }
    });
    for length in unique.len().max(1)..ins.len() {
        let mut possible_code: Vec<Option<char>> = vec![None; length];
        let validate = hashmap.iter().all(|(&i, &c)| {
            let i = i % length;
            match possible_code[i] {
                None => {
                    possible_code[i] = Some(c);
                    true
                }
                Some(v) => c == v,
            }
        });
        if validate {
            return Some(length as u64);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fns() {
        get_all_combi_n(stringify!(rgb));
    }
    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }
}
