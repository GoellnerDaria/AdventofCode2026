use std::collections::HashMap;
use std::fs;
use crate::day1;

pub fn solve(){
    println!("day 1 Part 1: {}",part1());
    println!("day 1 Part 2: {}",part2());

}
fn part1() ->i32{

    let input = fs::read_to_string("src/day1/day1.txt").
        unwrap().lines().map( |s| s.parse::<i32>().unwrap()).collect::<Vec<i32>>();

let mut occurrences =HashMap::<i32,i32>::new();
    for i in &input {

        if  !occurrences.contains_key(i) {
            occurrences.insert(*i, 0);
        }
        else {
            *occurrences.get_mut(i).unwrap()+=1;
        }
    }
    let mut first=(0,0);
    let mut second =(0,0);
    let mut third =(0,0);
    for occurrence in occurrences {
        if occurrence.1>=first.1 {
            third=second;
            second=first;
            first=occurrence;
        }else if occurrence.1>=second.1 {
            third=second;
            second=occurrence;
        } else if occurrence.1>=third.1 {
            third=occurrence;
        }
    }

        first.0*second.0*third.0
}
fn part2() ->i32{

    let input = fs::read_to_string("src/day1/day1.txt").
        unwrap().lines().map( |s| s.parse::<i32>().unwrap()).collect::<Vec<i32>>();

    let mut occurrences =HashMap::<i32,i32>::new();
    for i in &input {

        if  !occurrences.contains_key(i) {
            occurrences.insert(*i, 0);
        }
        else {
            *occurrences.get_mut(i).unwrap()+=1;
        }
    }
    let mut first=(0,100);
    let mut second =(0,100);
    let mut third =(0,100);
    for occurrence in occurrences {
        if occurrence.1<=first.1 {
            third=second;
            second=first;
            first=occurrence;
        }else if occurrence.1<=second.1 {
            third=second;
            second=occurrence;
        } else if occurrence.1<=third.1 {
            third=occurrence;
        }
    }

    first.0*second.0*third.0
}