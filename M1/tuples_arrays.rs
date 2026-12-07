fn main ()
{
    let person : (&str , i32 , f32 , &str) = ("Sovan", 32 , 20.3 , "Pass");

    let arr : [i32 ; 5] = [20, 32, 9, 3, 98];

    println!("Here is the array {:?}", arr); // basically syntax to print a whole array in

    // basically decalring a tuple in rust 

    println!("Hey my name is : {0}", person.0);
}