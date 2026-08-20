mod terminal;
use terminal::{welcome_message, get_input, write_output};
use bosh::{answer_question};


#[tokio::main]
async fn main() {
    let question = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if !question.is_empty() { 
        println!("{}", answer_question(&question).await.unwrap()); // TODO: fix unwrap
        return;
    }
    
    welcome_message();
    loop { // An agent is simply a loop that takes user input, sends it to the model, and prints the response
        let user_input = get_input();
        let response = answer_question(&user_input).await;
        match response {
            Ok(r) => write_output(&r),
            Err(e) => write_output(&format!("Error: {}", e)),
        }
        //somehow break out if xxx
        // break;
    }
}

