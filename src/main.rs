use clap::{Parser,Subcommand};
use std::fs::File;
use std::io::{Read,Write};

#[derive(Parser)]
#[command(author,version,about,long_about=None)]
struct Cli{
    #[command(subcommand)]
    command : Commands,
}

#[derive(Subcommand)]
enum Commands{
    Read{
        #[arg(short,long)]
        file : String,
    },
    Write {
        #[arg(short,long)]
        file : String,
        #[arg(short,long)]
        content : String,
    },
}

fn read_file(path:&str)->std::io::Result<()>{
    let mut file = File::open(path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    println!("{}",content);
    Ok(())
}

fn write_file(path:&str,content:&str)->std::io::Result<()>{
    let mut file = File::open(&path)?;
    file.write_all(content.as_bytes())?;
    println!("content written here is {}",path);
    Ok(())
}

fn main(){
    let cli = Cli::parse();

    match cli.command{
        Commands::Read{file}=>{
            if let Err(err) = read_file(&file){
                eprintln!("Error Reading file : {}",err);
            }
        },
        Commands::Write{file,content}=>{
            if let Err(err) = write_file(&file,&content){
                eprintln!("Error writing file : {}",err);
            }
        }
    }
}
