use crate::database::{Database,Memory};
use tauri::State;
#[tauri::command]
pub fn list_memories(database:State<'_,Database>)->Result<Vec<Memory>,String>{database.list_memories().map_err(|e|e.to_string())}
#[tauri::command]
pub fn create_memory(database:State<'_,Database>,category:String,content:String,confidence:f64,source_refs:Vec<String>)->Result<Memory,String>{
 let category=category.trim();let content=content.trim();
 if category.is_empty()||category.chars().count()>60{return Err("Categoria deve ter entre 1 e 60 caracteres.".into())}
 if content.is_empty()||content.chars().count()>4000{return Err("Memória deve ter entre 1 e 4.000 caracteres.".into())}
 if !confidence.is_finite()||!(0.0..=1.0).contains(&confidence){return Err("Confiança deve estar entre 0 e 1.".into())}
 let refs=serde_json::to_string(&source_refs).map_err(|e|e.to_string())?;
 database.create_memory(category,content,confidence,&refs).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn update_memory(database:State<'_,Database>,id:String,category:String,content:String,confidence:f64,source_refs:Vec<String>,status:String)->Result<bool,String>{
 let category=category.trim();let content=content.trim();
 if category.is_empty()||category.chars().count()>60{return Err("Categoria inválida.".into())}
 if content.is_empty()||content.chars().count()>4000{return Err("Conteúdo inválido.".into())}
 if !confidence.is_finite()||!(0.0..=1.0).contains(&confidence){return Err("Confiança deve estar entre 0 e 1.".into())}
 if !["candidate","confirmed","rejected","archived"].contains(&status.as_str()){return Err("Status de memória inválido.".into())}
 let refs=serde_json::to_string(&source_refs).map_err(|e|e.to_string())?;
 database.update_memory(&id,category,content,confidence,&refs,&status).map(|n|n>0).map_err(|e|e.to_string())
}
