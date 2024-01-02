use std::env;
use std::fs::{self, File, read_dir};
use std::process::{exit,Command};
use std::io::{Read,Write,stdin,stdout,ErrorKind};
use std::path::PathBuf;
const FILE_TYPES_COUNT:usize=5;
const FILE_TYPES: [&str; FILE_TYPES_COUNT] = ["image", "video", "audio", "text", "pdf"];

macro_rules! match_handle{
    (
        function:$function:expr,
        $(success_operation:{$success_operation:expr},)?
        error_var:$e:pat_param,
        $(error_operation:{$error_operation:expr})?
    )=>
    (
        match $function {
            Ok(_)=>{$($success_operation)?}
            Err($e)=>{$($error_operation)?}
        }
    );
    (
        arg:$arg:expr,
        $(match_type:$match_type:pat_param|match_type_operation:{$match_type_operation:expr},)+
        other_case_operation:$other_case_operation:expr
    )=>
    (
        match $arg {
            $($match_type=>$match_type_operation,)+
            _=>$other_case_operation
        }
    )
    
}
macro_rules! file_or_dir_create{
    (dir:$dir_path:expr,file_type:$file_type:expr)=>(match_handle!(
        function:fs::create_dir(&$dir_path),
        success_operation:{println!("\x1b[34m{} directory\x1b[0m created\x1b[0m", &$file_type)},
        error_var:e,
        error_operation:{
            match_handle!(
                arg: e.kind(),
                match_type:ErrorKind::AlreadyExists|match_type_operation:{println!("\x1b[34m{} directory\x1b[0m \x1b[1mfound\x1b[0m", &$file_type)},
                other_case_operation:{println!("Problem creating {} directory\n\x1b[1;31mError:\x1b[0m {}", &$file_type, e)}
            )
        }
    ));
    (file:$file_path:expr,file_name:$file_name:expr)=>(if PathBuf::from($file_path).is_file()==true{println!("\x1b[32m{} file\x1b[0m \x1b[1mfound\x1b[0m", &$file_name)}else{
        match_handle!(
            function:File::create($file_path),
            success_operation:{println!("\x1b[32m{} file\x1b[0m created",&$file_name)},
            error_var:e,
            error_operation:{println!("Problem creating {} file\n\x1b[1;31mError:\x1b[0m {}", &$file_name,e)}
        )
    });
}
fn main(){

    let args: Vec<String> = env::args().collect();//Send command line arguement to variable
    check_args(&args); //Check for correct number of arguements
    let source_dir:&String=&args[1];
    let dest_dir:&String=&args[2];
    let source_dir_path:PathBuf=args[1].clone().into();

    if source_dir_path.is_dir()==false{
        eprintln!("Source directory does not exist\n\x1b[1;31mAborting operation..\x1b[0m");
        exit(1);
    }

    //Prompt for confirmation
    println!("\x1b[34m***File Transfer Utility***\x1b[0m\n\nTransferring files \x1b[1mFROM: \x1b[36m{}\x1b[39m TO: \x1b[33m{}\x1b[0m", source_dir, dest_dir);
    print!("Confirm operation?[Press 'y' to continue, 'n' to exit]: ");
    stdout().flush().expect("Error flushing stdout");
    if validate_user_input() == true {
        println!("'y' chosen\n\x1b[1mContinuing operation..\x1b[0m")
    } print!("\n");

    //Create destination directory if it does not exist
    file_or_dir_create!(dir:&args[2], file_type:format!("\x1b[1;33mDestination"));
    //Create directories and log files for categories in FILE_TYPES array
    create_dirs_and_log_files(dest_dir);
    
    let mut all_files:Vec<String>=Vec::new();
    println!("Collecting files from source directory..");
    collect_files(source_dir_path, &mut all_files);

    let mut sorted_files:Vec<Vec<(String,String)>>=Vec::new();
    for _ in 0..FILE_TYPES_COUNT+1{
        sorted_files.push(Vec::new());
    }
    sort_files(all_files,&mut sorted_files);
    copy_files(dest_dir,sorted_files);

}

//Check for correct number of command line arguements
fn check_args(args: &Vec<String>){
    if args.len() != 3 {
        if args.len() < 3 {
            println!("\x1b[31mInsufficient number of arguements\x1b[0m");
        } 
        else if args.len() > 3 {
            println!("\x1b[31mToo many arguements\x1b[0m");
        }
        println!("\x1b[1;34mUsage:\x1b[39m {} \x1b[36msource_directory_path\x1b[39m \x1b[33mdest_directory_path\x1b[0m", &args[0]);
        exit( 1)
    }
}

//Validate user's input
fn validate_user_input()->bool{
    let mut buffer=[0;1];
    let user_input=stdin().read_exact(&mut buffer);
    match user_input{
        Ok(_)=>{
            match buffer[0] as char {
                'y'=>{return true}
                'n'=>{println!("'n' chosen. Aborting..");exit(1)}
                _=>{println!("Invalid input. Aborting...");exit(1)}
            }
        }
        Err(e)=>{println!("Problem reading user input\n\x1b[31mError: {}", e)}
    }
    false
}

//Create categorised directories and log files and initialise file count variables
fn create_dirs_and_log_files(dest_dir:&String){
    for file_type in FILE_TYPES{
        
        //Constructing paths
        let dir_path=format!("{}/{}s", dest_dir, file_type );
        let log_file_path=format!("{}/{}s.log", &dir_path, file_type);
        
        file_or_dir_create!(dir:dir_path,file_type: &dir_path);
        file_or_dir_create!(file:&log_file_path,file_name: &log_file_path);
    }
    let other_files_dir_path=format!("{}/other files",&dest_dir);
    let other_files_log_path=format!("{}/other_files.log",&other_files_dir_path);
    let script_log_path=format!("{}/script.log",&dest_dir);
    let copied_files_log_path=format!("{}/copied_files.log", &dest_dir);
    file_or_dir_create!(dir:&other_files_dir_path,file_type:format!("other files"));
    file_or_dir_create!(file:&other_files_log_path,file_name:format!("other files/other_files.log"));
    file_or_dir_create!(file:&script_log_path,file_name:format!("script.log"));
    file_or_dir_create!(file:&copied_files_log_path,file_name:format!("copied_files.log"));
}
fn collect_files(source_dir_path:PathBuf, mut all_files:&mut Vec<String>){
    for entry in read_dir(source_dir_path).expect("Error reading directory"){
        let entry=entry.expect("Error reading entry").path();
        println!("\x1b[1;F {}",entry.display());
        if entry.is_dir(){
            collect_files(entry,&mut all_files);
        }else{
            all_files.push(String::from(entry.to_str().expect("Error reading Path to string")));
        }
    }
}
fn sort_files(all_files:Vec<String>,sorted_files:&mut Vec<Vec<(String,String)>>){
    println!("Sorting files..");
    for file in all_files{
        let mut file_type_vec_u8=Command::new("file").args(["--mime-type","-b",&file]).output().expect("Error reading from file command").stdout;
        file_type_vec_u8.pop();
        let file_type=String::from_utf8(file_type_vec_u8).expect("Error converting file type u8 to string");
        for (type_index,f_type) in FILE_TYPES.iter().enumerate(){
            if file_type.contains(f_type){
                sorted_files[type_index].push((file.clone(),file_type.clone()));
                break;
            }
            else if type_index+1==FILE_TYPES_COUNT{
                sorted_files[FILE_TYPES_COUNT].push((file.clone(),file_type.clone()));
            }
        }
    }
}
fn copy_files(dest_dir:&String,sorted_files:Vec<Vec<(String,String)>>){
    for (type_index,type_vec) in sorted_files.iter().enumerate(){
        if type_index==FILE_TYPES_COUNT{
            for file_and_file_type in type_vec{
                println!("\x1b[2mNot copied {} type {}\x1b[0m",file_and_file_type.0,file_and_file_type.1)
            }
        }else{
            for file_and_file_type in type_vec{
                if PathBuf::from(format!("{}/{}s/{}",dest_dir,FILE_TYPES[type_index],PathBuf::from(&file_and_file_type.0).file_name().expect("Error").to_str().expect("Error converting to &str"))).is_file(){
                    println!("{} type: {} \x1b[1mfound\x1b[0m",file_and_file_type.0,file_and_file_type.1)
                }else{
                    Command::new("cp").args([&file_and_file_type.0,&format!("{}/{}s",dest_dir,FILE_TYPES[type_index])]).output().expect("Problem copying files");
                    println!("Copied {} type {}",file_and_file_type.0,file_and_file_type.1)
                }
            }
        }
    }
}