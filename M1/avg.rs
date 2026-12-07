//  here is the function to calculate the average of two numbers

fn avg(a : f32 , b : f32) -> f32    
{
    let avg = (a + b) / 2.0 ;
    return avg ;
}

// main funcion of the avg calculator 
fn main ()
{
    let res = avg(20.0 , 10.5);

    println!("Here is the average of two numbers {}", res);
}