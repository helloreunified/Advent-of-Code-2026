mod module;
use std::error::Error;
use std::io::{self, Read};
use module::day2::_day2;

fn inputcurl(day: u32) -> Result<String, Box<dyn Error>> {
    if day == 0 || day > 25 {
        return Err("invalid day".into());
    }

    let mut ret: String = String::new();
    let url: String = format!("https://adventofcode.com/2026/day/{}/input", day);

    dotenvy::dotenv().ok();
    let session = std::env::var("AOC_SESSION")?;        
    
    let mut rd = ureq::get(url)
            .header("Cookie", &format!{"session={}", session})
            .call()?.into_body().into_reader();
    rd.read_to_string(&mut ret)?;
    
    Ok(ret)
}

fn dayread() -> Result<u32, Box<dyn Error>>  {
    let mut input = String::new();
    
    io::stdin().read_line(&mut input)?;
    
    let day: u32 = input.trim().parse()?;
    Ok(day)
}

fn main() -> Result<(), Box<dyn Error>> {
    // i favor always returning functions
    let day = dayread()?;
    let input = inputcurl(day)?;
    
    // calls the function and transfer stdin
    println!("{}", _day2(input.as_bytes())?);
    Ok(())
}
