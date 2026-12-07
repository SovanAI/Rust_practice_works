fn main() {
    let value = "100";

    let value: i32 = value.parse().unwrap(); 
    // here the parse() function use to change the data-type or typecasting 
    // the unwrap() is used to fetch the inner value

    println!("{value}");
    kill_dip();
}

fn kill_dip() 
{
    println!("Hey I want to kill you with Khukri");
}