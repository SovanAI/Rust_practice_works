use std::io; 

fn add_sum (a : i32 , b : i32) -> i32
{
    // user define function for addition 
    a + b  // no semi colone need this work as return variable 
}


fn main()
{   
    let var = add_sum(10, 30);
    println!("Here is the {}", var );
}