use std::io::BufRead;
use std::error::Error;
use std::cmp::min;

fn _translate(c: u8) -> u32 {
    match c {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        }
}

fn _permute(items: &mut Vec<usize>, start: usize) -> u32 {
    if start == items.len() {
        let mut loss: u32 = 0;
    
        for i in 0..items.len() {
            let a = if i == 0 { 0 } else { items[i-1] };
            let b = items[i];
    
            let steps = (b + 5 - a) % 6 + 1;
            loss += (6 - steps) as u32;
        }
    
        return loss;
    }
    
    let mut ret: u32 = u32::MAX;
    for i in start..items.len() {
        items.swap(start, i);
        ret = min(ret, _permute(items, start + 1));
        items.swap(start, i);
    }
    ret
}

pub fn _day2(input: impl BufRead) -> Result<String, Box<dyn Error>> {
    let mut _pos: u32 = 0;
    let mut _dist: u32 = 0;
    let mut _freq = [0u32; 6];
    
    for line in input.lines() {
        for c in line?.bytes() {
            let _p1 = || {
                let end = _translate(c);
                let steps = (end + 5 - _pos) % 6 + 1;
                
                _dist += steps;
                _pos = end;
            };
            
            let mut _p2 = || {
                _freq[_translate(c) as usize] += 1;
            };
            
            _p2();
        }
    }
    
    let _part1 = _dist;
    let _part2 = {
        let total = 6 * _freq.iter().sum::<u32>();
        
        let mut items: Vec<usize> = (0..6)
                        .filter(|&x| _freq[x] != 0)
                        .collect();
        let loss = _permute(&mut items, 0);
        
        (total - loss)
    };
    
    let ans = _part2;
    let ret = format!("{}", ans);
    Ok(ret)
}