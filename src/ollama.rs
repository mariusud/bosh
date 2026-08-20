use ollama_rs::{
     generation::{
          chat::{request::ChatMessageRequest, ChatMessage},
          tools::ToolCall,
      },
    models::ModelOptions,
    Ollama,
};
use crate::tools::{
    list_files::list_files_ollama,
    list_files::list_files,
    read_file::read_file,
    read_file::read_file_ollama,
};

const MODEL: &str = "qwen3:14b";

const TOOLS_PROMPT: &str = "
     You answer questions about a code repository.
     Use tools before answering.
     Answer the exact user question.
     Do not summarize search results.
     Do not give recommendations unless asked.
     If a search result is broad or inconclusive, search more specific terms or read files.
     ";


const ANSWER_PROMPT: &str = "
     Answer the user's exact question from the evidence above.
     2-4 sentences of plain language. No headings, no lists, no summary of the code, no recommendations.
     No 'likely' or 'probably' — if the evidence doesn't answer it, say what you couldn't find.
     End with one line: Source: <the file paths you actually used>
     ";

async fn execute_tool(
      tool_call: ToolCall,
  ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
      match tool_call.function.name.as_str() {
          "list_files_ollama" => {
              let pattern = tool_call.function.arguments["pattern"]
                  .as_str()
                  .unwrap_or("");

              Ok(list_files(&pattern).unwrap_or_else(|e| format!("search error: {e}")))
          }

          "read_file_ollama" => {
              let path = tool_call.function.arguments["file_path"]
                  .as_str()
                  .unwrap_or("");

              Ok(read_file(path).unwrap_or_else(|e| format!("read_file error: {e}")))
          }

          name => Ok(format!("Unknown tool: {name}")),
      }
}

pub async fn answer_question(
      question: &str,
  ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    agent_loop(question).await
}

async fn agent_loop(
      question: &str,
  ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
      let ollama = Ollama::default();
        let system_prompt = std::env::var("BOSH_SYSTEM_PROMPT")
      .unwrap_or_else(|_| TOOLS_PROMPT.to_string());

      let mut messages = vec![
        ChatMessage::system(system_prompt),
        ChatMessage::user(question.to_string()),
      ];

    eprintln!("[Question] {question}");

      for turn in 1..=5 {
        eprintln!("[Turn {turn}]");
        let request = ChatMessageRequest::new(MODEL.to_string(), messages.clone())
            .options(ModelOptions::default().num_ctx(16384))
            .add_tool(list_files_ollama)
            .add_tool(read_file_ollama);

        let response = ollama.send_chat_messages(request).await?;
        let message = response.message;

        if message.tool_calls.is_empty() {
            break;
        }

        messages.push(message.clone());

        for tool_call in message.tool_calls {
            eprintln!("[Tool call] {} [{:?}]", tool_call.function.name, tool_call.function.arguments);

            let result = execute_tool(tool_call).await?;
            messages.push(ChatMessage::tool(result));
        }
      }

    // Both exits land here. No .add_tool, so the model can't search again and can't fall back
    // on summarizing the dump — it has to answer from the evidence above.
    eprintln!("[Answer]");
    messages[0] = ChatMessage::system(ANSWER_PROMPT.to_string());
    let request = ChatMessageRequest::new(MODEL.to_string(), messages)
        .options(ModelOptions::default().num_ctx(16384));
    Ok(ollama.send_chat_messages(request).await?.message.content)
}