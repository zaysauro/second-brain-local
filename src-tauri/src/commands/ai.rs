use crate::database::{ChatMessage,Database};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::time::Duration;
use tauri::State;

#[derive(Serialize)] pub struct OllamaStatus { pub available:bool,pub version:Option<String>,pub models:Vec<String>,pub error:Option<String> }
#[derive(Deserialize)] struct Tags { models:Option<Vec<Model>> }
#[derive(Deserialize)] struct Model { name:String }
fn client()->Result<reqwest::blocking::Client,String>{reqwest::blocking::Client::builder().timeout(Duration::from_secs(90)).build().map_err(|e|e.to_string())}
#[tauri::command]
pub fn ollama_status()->OllamaStatus{
 let c=match client(){Ok(c)=>c,Err(e)=>return OllamaStatus{available:false,version:None,models:vec![],error:Some(e)}};
 match c.get("http://127.0.0.1:11434/api/tags").send(){
  Ok(r) if r.status().is_success()=>match r.json::<Tags>(){Ok(t)=>OllamaStatus{available:true,version:None,models:t.models.unwrap_or_default().into_iter().map(|m|m.name).collect(),error:None},Err(e)=>OllamaStatus{available:false,version:None,models:vec![],error:Some(e.to_string())}},
  Ok(r)=>OllamaStatus{available:false,version:None,models:vec![],error:Some(format!("Ollama respondeu HTTP {}",r.status()))},
  Err(e)=>OllamaStatus{available:false,version:None,models:vec![],error:Some(e.to_string())}
 }
}
#[tauri::command]
pub fn embed_pending_documents(database:State<'_,Database>,model:String)->Result<usize,String>{
 if model.trim().is_empty(){return Err("Informe um modelo de embedding.".into())}
 let pending=database.documents_for_embedding(&model).map_err(|e|e.to_string())?;let c=client()?;
 let mut count=0;
 for (id,content) in pending {
  let response=c.post("http://127.0.0.1:11434/api/embed").json(&json!({"model":model,"input":content.chars().take(12000).collect::<String>()})).send().map_err(|e|e.to_string())?;
  if !response.status().is_success(){return Err(format!("Ollama embeddings: HTTP {}",response.status()))}
  let value:Value=response.json().map_err(|e|e.to_string())?;
  let vector=value.get("embeddings").and_then(|v|v.get(0)).ok_or("Resposta de embedding inválida")?;
  database.store_embedding(&id,&model,&vector.to_string()).map_err(|e|e.to_string())?;count+=1;
 }
 Ok(count)
}
#[tauri::command]
pub fn ask_local_brain(database:State<'_,Database>,question:String,model:String,embedding_model:String,conversation_id:String)->Result<String,String>{
 if question.trim().is_empty(){return Err("Digite uma pergunta.".into())}
 if conversation_id.trim().is_empty()||conversation_id.len()>128{return Err("Identificador de conversa inválido.".into())}
 if model.trim().is_empty(){return Err("Informe o modelo Ollama (ex.: qwen3.5:9b).".into())}
 let vector_value=client()?.post("http://127.0.0.1:11434/api/embed").json(&json!({"model":embedding_model,"input":question})).send().ok().filter(|r|r.status().is_success()).and_then(|r|r.json::<Value>().ok()).and_then(|v|v.pointer("/embeddings/0").cloned());
 let semantic=vector_value.and_then(|v|serde_json::from_value::<Vec<f32>>(v).ok()).and_then(|v|database.semantic_search(&v,&embedding_model,6).ok()).unwrap_or_default();
 let context=if !semantic.is_empty(){semantic.iter().map(|(id,name,body,score)|format!("\n### {name} [documento: {id}] (similaridade {:.2})\n{} ",score,body.chars().take(1600).collect::<String>())).collect::<String>()}else{
  let terms=question.split_whitespace().filter(|w|w.chars().count()>2).map(|w|format!("\"{}\"",w.replace('"',""))).take(8).collect::<Vec<_>>().join(" OR ");
  let hits=if terms.is_empty(){vec![]}else{database.search_documents(&terms,6).unwrap_or_default()};
  hits.iter().map(|(id,name,body)|format!("\n### {name} [documento: {id}]\n{body}")).collect::<String>()
 };
 let memories=database.list_memories().unwrap_or_default().into_iter().filter(|m|m.status=="confirmed").map(|m|format!("\n- {}: {} [memória: {}]",m.category,m.content,m.id)).collect::<String>();
 let context=format!("{context}\n\nMEMÓRIAS CONFIRMADAS:{memories}");
 let history=database.chat_history(&conversation_id,8).unwrap_or_default().into_iter().map(|m|format!("{}: {}",m.role,m.content)).collect::<Vec<_>>().join("\\n");
 let prompt=format!("Responda em português usando prioritariamente o contexto local abaixo. Cite documentos usando seus identificadores [documento: ...] e memórias como [memória: ...]. Se não houver evidência suficiente, diga claramente. Não invente fontes.\n\nCONTEXTO LOCAL:{context}\n\nHISTÓRICO RECENTE:{history}\n\nPERGUNTA: {}",question);
 let response=client()?.post("http://127.0.0.1:11434/api/chat").json(&json!({"model":model,"stream":false,"messages":[{"role":"user","content":prompt}]})).send().map_err(|e|format!("Não foi possível conectar ao Ollama: {e}"))?;
 if !response.status().is_success(){return Err(format!("Ollama respondeu HTTP {}",response.status()))}
 let value:Value=response.json().map_err(|e|e.to_string())?;
 let answer=value.pointer("/message/content").and_then(Value::as_str).map(str::to_owned).ok_or("Resposta do modelo em formato inesperado".to_string())?;
 database.save_chat_message(&conversation_id,"user",&question).map_err(|e|e.to_string())?;
 database.save_chat_message(&conversation_id,"assistant",&answer).map_err(|e|e.to_string())?;
 Ok(answer)
}

#[tauri::command]
pub fn list_chat_history(database:State<'_,Database>,conversation_id:String)->Result<Vec<ChatMessage>,String>{
 if conversation_id.trim().is_empty()||conversation_id.len()>128{return Err("Identificador de conversa inválido.".into())}
 database.chat_history(&conversation_id,100).map_err(|e|e.to_string())
}
