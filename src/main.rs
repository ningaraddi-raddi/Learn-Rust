// fn main(){
//     //printing hello world in the rust 
//     println!("hello world");

//     //let is used to declare the variables in rust and generally it is immutable but if we want to make it mutable we can use mut keyword
//     let mut x :i32=5;
//     println!("The value of x is:{}",x);
//     let x=10;
//     println!("The value of x is:{}",x);
//     //variables in the rust
//     let name="Abhishek";
//     let age=22;
//     let is_admin=false;

//     println!("Name:{}\n Age:{}\n Is Admin:{}",name,age,is_admin);


//     //Constant variables are used to store values that never change.
//     //Another thing about constants, is that it is considered good practice to declare them with uppercase.
//     //It is not required, but useful for code readability and common for Rust programmers:




//     const Z:f64=3.14;
//     println!("the value of pi is:{}",Z);
// }





// fn main(){
//     //if else in rust
//     let age=18;
//     if age<18{
//         println!("you are not eligible to vote");
//     }
//     else{
//         println!("you are eligible to vote");
//     }
// }



//loops in rust
//3 types of loops in rust 
    //1. loop
    //2. while
    //3. for

//loop => this will never end until we use break statement
// fn main(){
//     let mut count=0;
//     loop{
//         count+=1;
//         println!("the value of count is:{}",count);
//         if count==5{
//             break;
//         }
//     }
// }


//while loop
// fn main(){
//     let mut count=0;
//     while count<=5{
//         println!("the value of the count is:{}",count);
//         count+=1;
//     }
// }



//for loop
fn main(){
    for i in 1..=6{
        println!("the value of i is:{}",i);
    }
}