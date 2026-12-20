use std::io;

struct Ticket {
    fname: String,
    lname: String,
    age: u8,
    weight: u8,
    packages: u8,
    price: u8,
    status: TicketStatus
}

impl Ticket {
    fn show(mut self)
    {
        println!("\nTrain ticket for you costs {}$ would you buy it ? (y or n )" , self.price);
        let mut c: String = String::new();
        io::stdin().read_line(&mut c).expect("failed to get your anwerse");
        let c: &str = c.trim();

        if c == "y" || c == "Y"
        {
            self.status = TicketStatus::Confirmed;
        }

        println!("\nhave a good trip.");
        println!("\nTrain ticket\n");
        println!("Full name : {} {}" , self.fname , self.lname);
        println!("Age : {}" , self.age);
        println!("Weight : {}" , self.weight);
        println!("Package count : {}", self.packages);
        println!("Price : {}$" , self.price);
        
        if self.status == TicketStatus::Confirmed
        {
            println!("confirmed.");
        }
        else
        {
            println!("not confirmed.");
        }
    }
}

#[derive(PartialEq)]
enum TicketStatus {
    NotConfirmed,
    Confirmed
}

fn price(w: u8, p: u8) -> u8
{
    ((w / 30) * 2) + (p * 5)
}

fn data() -> Ticket
{
    println!("Enter your first name : ");
    // create new string
    let mut fname: String= String::new(); 
    // get fname from user
    io::stdin().read_line(&mut fname).expect("cannot read that!");
    // trim fname so empty space is no longer here
    let fna: &str = &fname.trim();

    // same for lname
    println!("Enter your last name : ");
    let mut lname: String = String::new();
    io::stdin().read_line(&mut lname).expect("input failed");
    let ln: &str = &lname.trim();

    println!("Enter your age : ");
    // now its time for the age
    // first we will make a string cause input returns string 
    let mut age: String = String::new();
    // then we will get it from input
    io::stdin().read_line(&mut age).expect("failed to get from input");
    // now we will erase empty spaces and parse it to unsigned 8bit
    let a: u8 = age.trim().parse().expect("enter a valid number for age!");

    println!("Enter your weight : ");
    // same for weight
    let mut weight: String = String::new();
    io::stdin().read_line(&mut weight).expect("failed to get weight");
    let w: u8 = weight.trim().parse().expect("enter valid number for weight!");

    println!("Enter your packages count : ");
    // same for packages too 
    let mut pack: String = String::new();
    io::stdin().read_line(&mut pack).expect("failed to get packages count!");
    let p: u8 = pack.trim().parse().expect("failed to get packages count enter valid number!");

    Ticket {
        fname:(fna.to_string()),
        lname:(ln.to_string()),
        age:a,
        weight:w,
        packages:p,
        price:price(w, p),
        status: TicketStatus::NotConfirmed
    }

    // TicketStatus::Confirmed;

    // return Ticket;

    // (fname.to_string() , lname.to_string() , age , weight , pack , price(weight, pack))
}

fn main()
{
    println!("\nWelcome to our train , enter your information to buy a ticket.\n");

    data().show();
}