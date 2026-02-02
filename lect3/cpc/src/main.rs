fn main() {
    //variables
    let mut x = 5;
    println!("the value of X is: {} ",x);
    x = 6;
    println!("the value of X is: {} ",x);

    //const
    const SUBSCRIBER_COUNT:u32 = 100_000;
    println!("the value of CONST is: {} ",SUBSCRIBER_COUNT);

    //Shadowing
    let y = 5;
    println!("the value of Y is: {} ",y);
    let y = y + 1; //shadowing
    println!("the value of Y is: {} ",y);
    {
        let y = y * 2; //shadowing in inner scope
        println!("the value of Y in inner scope is: {} ",y);
    }

    //Integer
    let a = 98_222; //Decimal
    let b = 0xff; //Hexadecimal
    let c = 0o77; //Octal
    let d = 0b1111_0000; //Binary
    let e = b'A'; //Byte (u8 only)
    println!("Integer values: {}, {}, {}, {}, {}",a,b,c,d,e);

    let f: u8 = 255; //Unsigned 8-bit integer
    println!("The value of f is: {}",f);
    //let f: u8 = 256; //This will cause a compile-time error: literal out of range for `u8`

    //Floating-Point numbers
    let f = 2.0; //f64
    let g: f32 = 3.0; //f32
    println!("Floating-Point values: {}, {}",f,g);

    //addtion
    let sum = 5 + 10;
    println!("The sum is: {}",sum);
    //subtraction
    let difference = 95.5 - 4.3;
    println!("The difference is: {}",difference);
    //multiplication
    let product =  4 * 30;
    println!("The product is: {}",product);
    //division
    let quotient = 56.7 / 32.2;
    println!("the qoutient is:{}",quotient);
    //remainder
    let remainder = 43 % 5;
    println!("the remainder is: {}",remainder);

    //Boolean
    let t = true;
    let f: bool = false; //with explicit type annotation
    println!("Boolean values: {}, {}",t,f);

    //Character
    let c = 'z';
    let z: char = 'Z'; //with explicit type annotation
    let heart_eyed_cat = '😻';
    println!("Character values: {}, {}, {}",c,z,heart_eyed_cat);

    //Compound Types
    //Tuple
    let tup = ("nikhil",23,6.45);
    //accessing tuple elements dot notation
    let first_element = tup.0; 
    let second_element = tup.1;
    let third_element = tup.2;
    println!("Tuple elements: {}, {}, {}",first_element,second_element,third_element);
    //destructuring a tuple
    let (name,age,height) = tup; 
    println!("Name: {}, Age: {}, Height: {}",name,age,height);

    //arrays
    let error_codes = [200,404,500];
    let not_found = error_codes[1];
    //let not_found = error_codes[3]; //this will cause a runtime panic: index out of bounds
    println!("The error code is: {}",not_found);


    let byte = [0;8]; //array of 8 elements, all initialized to 0
    println!("Array of bytes: {:?}",byte);
    let first = byte[0];
    println!("The first byte is: {}",first);
    let second = byte[1];
    println!("The second byte is: {}",second);

    another_function();
    another_function_with_params(5,10);
    let another_function_with_params_and_return_type = another_function_with_params_and_return_type(10,20);
    println!("the return value from another_function_with_params_and_return_type is: {}",another_function_with_params_and_return_type);
    let another_function_with_params_and_return_type_explicitly = another_function_with_params_and_return_type_explicitly(20,30);
    println!("the return value from another_function_with_params_and_return_type_explicitly is: {}",another_function_with_params_and_return_type_explicitly);

    //control flow
    controlflow();
    loop {
        println!("nikhil");
        break;
    }

    let mut counter =0;

    let res= loop {
        counter += 1;
        if counter == 10 {
            println!("{}",counter);
            break counter;
        } else {
            println!("{}",counter);
        }
    };

    println!("{res}");

    while counter != 0 {
        println!("nikhil");
        counter -= 1;
    }

    let a = [0,1,2,3,4,5];

    for i in a.iter(){
        println!("{}",i);
    }

    for numb in 1..5 {
        println!("{}",numb);
    }
    //line comment
    /*
        block comment
     */
}

fn another_function(){
    println!("Hello from another function!");
}

fn another_function_with_params(x:i32,y:i32){
    println!("the value of x is: {}",x);
    println!("the value of y is: {}",y);
}

fn another_function_with_params_and_return_type(x:i32,y:i32) -> i32 {
    x+y //expression without semicolon returns the value and this is called implicit return 
}
fn another_function_with_params_and_return_type_explicitly(x:i32,y:i32) -> i32 {
    return x+y; //explicit return using the return keyword    
}

// control flow
fn controlflow() -> i32 {
 let number = 5;

 if number < 10 {
    println!("the number is less than 10");
 } else if number == 10 {
    println!("Equal to 10");
 } else {
    println!("greater than 10");
 }


 let condition = true;
 let result = if condition { 5 } else { 6 };
 return result;
}