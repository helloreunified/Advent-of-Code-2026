use std::error::Error;
use std::io::BufRead;

pub fn _day1(input: impl BufRead) -> Result<String, Box<dyn Error>> {
    let mut freq = [(0u32, 0u32); 1000];
    for line in input.lines() {
        let line = line?;
        let got: usize = line.trim().parse()?;
        
        freq[got].0 += 1;
        freq[got].1 = got as u32;
    }
    
    freq.sort();
    let _part1: u64 = freq.iter().rev().take(3).map(|x| x.1 as u64).product();
    let _part2: u64 = freq.iter().filter(|x| x.0 != 0).take(3).map(|x| x.1 as u64).product();
    
    // those always have a ret var regardless;
    // answer variable dictates what to print.
    // answer variants must have an underscore
    let ans = _part2;
    let ret = format!("{}", ans);
    Ok(ret)
}