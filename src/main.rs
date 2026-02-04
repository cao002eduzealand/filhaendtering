use std::fs::{File, OpenOptions};
use std::{fs, io};
use std::io::{Read, Write};

fn main() {
    loop {
        println!("===== Filhåndterings Menu =====");
        println!("1 - Opret fil -");
        println!("2 - Læs fil (vis indhold)-");
        println!("3 - Tilføj tekst til fil (append)-");
        println!("4 - Tøm indhold (uden at slette) -");
        println!("5 - Slet fil - ");
        println!("q - Afslut -");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Kunne ikke læse input");
        let choice = input.trim();

        match choice {
            "1" => if let Err(e) = skriv_ny_tekst(){
                println!("Fejl: {}", e);
            }
            "2" => if let Err(e) = læs_fil(){
                println!("Fejl: {}", e);
            },
            "3" => if let Err(e) = tilføj_tekst(){
                println!("Fejl: {}", e);
            },
            "4" => if let Err(e) = tøm_fil(){
                println!("Fejl: {}", e);
            }
            "5" => if let Err(e) = slet_fil(){
                println!("Fejl: {}", e);
            }
            "q" => break,
            _ => {
                println!("Tast et gyldigt valg, som vises på menuen");
            }
        }


    }

}
fn skriv_ny_tekst() -> std::io::Result<()>{

    println!("Indtast navnet på den nye fil");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Kunne ikke læse input");

    let fil_navn = String::from(input.trim())+".txt";
    {
        let mut file  = File::create(&fil_navn)?;
        println!("Filen: '{}' er oprettet", fil_navn);

        println!("Skriv hvad du vil skrive til filen: ");
        let mut tekst = String::new();
        io::stdin().read_line(&mut tekst).expect("Kunne ikke læse input");
        file.write_all(tekst.as_bytes())?;
    }
    println!("Filen er skrevet til");
    Ok(())

}
fn læs_fil() -> std::io::Result<()> {

    println!("Indtast navnet på den fil du vil åbne");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Kunne ikke læse input");

    let fil_navn = String::from(input.trim())+".txt";
    let file_result = File::open(&fil_navn);

    // Er det sådan her vi skal håndterer det pænt? hvis man skriver forkert fil navn
    let mut file = match file_result {
        Ok(f) => f,
        Err(_) => {
            println!("Filen '{}' findes ikke. Prøv igen.", fil_navn);
            return Ok(());
        }
    };
    let mut contents = String::new();
file.read_to_string(&mut contents)?;


    println!("Filens indhold: '{}'", contents);

    Ok(())
}

fn tilføj_tekst() -> std::io::Result<()> {
    println!(" === Tilføj tekst til fil ===");

    println!("Indtast filnavn:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Kunne ikke læse input");

    let fil_navn = String::from(input.trim())+".txt";
    {
        let mut file =OpenOptions::new().append(true).open(fil_navn)?;

        println!("Skriv hvad du vil tilføje til filen: ");
        let mut tekst = String::new();
        io::stdin().read_line(&mut tekst).expect("kunne ikke læse input");
        file.write_all(tekst.as_bytes())?;
    }
    println!("teksten blev tilføjet til filen");
Ok(())
}

fn tøm_fil() -> std::io::Result<()> {

    println!("Indtast filnavn:");

let mut input = String::new();
std::io::stdin().read_line(&mut input).expect("Kunne ikke læse input");

    let fil_navn = String::from(input.trim());
    File::create(fil_navn +".txt")?.write_all("\n".as_bytes())?;

    println!("Filen er blevet tømt");
    Ok(())

}

fn slet_fil() -> std::io::Result<()> {

println!("Indtast navnet på filen du gerne vil slette:");
   let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Kunne ikke læse input");
    let fil_navn = String::from(input.trim())+".txt";

    fs::remove_file(fil_navn)?;
    print!("Filen er slettet");

    Ok(())

}



