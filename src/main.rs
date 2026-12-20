use std::io;

fn price(w: u8, p: u8) -> u8
{
    ((w / 30) * 2) + (p * 5)
}

fn data() -> (String , String , u8 , u8 , u8 , u8)
{
    println!("Enter your first name : ");
    // create new string
    let mut fname: String= String::new(); 
    // get fname from user
    io::stdin().read_line(&mut fname).expect("cannot read that!");
    // trim fname so empty space is no longer here
    let fname: &str = &fname.trim();

    // same for lname
    println!("Enter your last name : ");
    let mut lname: String = String::new();
    io::stdin().read_line(&mut lname).expect("input failed");
    let lname: &str = &lname.trim();

    println!("Enter your age : ");
    // now its time for the age
    // first we will make a string cause input returns string 
    let mut age: String = String::new();
    // then we will get it from input
    io::stdin().read_line(&mut age).expect("failed to get from input");
    // now we will erase empty spaces and parse it to unsigned 8bit
    let age: u8 = age.trim().parse().expect("enter a valid number for age!");

    println!("Enter your weight : ");
    // same for weight
    let mut weight: String = String::new();
    io::stdin().read_line(&mut weight).expect("failed to get weight");
    let weight: u8 = weight.trim().parse().expect("enter valid number for weight!");

    println!("Enter your packages count : ");
    // same for packages too 
    let mut pack: String = String::new();
    io::stdin().read_line(&mut pack).expect("failed to get packages count!");
    let pack: u8 = pack.trim().parse().expect("failed to get packages count enter valid number!");

    (fname.to_string() , lname.to_string() , age , weight , pack , price(weight, pack))
}

fn show(fname: String , ln: String , age: u8 , weight: u8 , pack: u8 , price: u8)
{
    println!("\nTrain ticket for you costs {price}$ would you buy it ? (y or n )");
    let mut c: String = String::new();
    io::stdin().read_line(&mut c).expect("failed to get your anwerse");
    let c: &str = c.trim();

    if c == "y" || c == "Y"
    {
        println!("\nhave a good trip.");
        println!("\nTrain ticket\n");
        println!("Full name : {fname} {ln}");
        println!("Age : {age}");
        println!("Weight : {weight}");
        println!("Package count : {pack}");
        println!("Price : {price}$");
        println!("Confirmed .");
    }
}

fn main()
{
    println!("\nWelcome to our train , enter your information to buy a ticket.\n");

    let data: (String , String , u8 , u8 , u8 , u8) = data();

    show(data.0,data.1,data.2,data.3,data.4,data.5);
}