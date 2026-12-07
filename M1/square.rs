fn square(a : f32) -> f32
{
    a * a 
}

fn main()
{
    let num = 10.0 ;
    let sq = square(num);
    println!("The square of the number {:?} is {:#?}", num , sq);
}