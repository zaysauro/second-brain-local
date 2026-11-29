use crate::database::Database;
use serde::Serialize;
use sha2::{Digest,Sha256};
use std::{fs, path::{Path,PathBuf}, process::Command};
use tauri::State;
use walkdir::WalkDir;

#[derive(Serialize)]
pub struct IndexReport { pub scanned:usize,pub indexed:usize,pub skipped:usize,pub errors:Vec<String> }
fn read_supported(path:&Path)->Result<(String,String),String>{
 let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_lowercase();
 let kind=match ext.as_str(){"md"|"markdown"|"mdown"=>"markdown","txt"|"text"|"rst"=>"text","pdf"=>"pdf",_=>return Err("Formato não suportado".into())};
 let bytes=fs::metadata(path).map_err(|e|e.to_string())?.len();
 if bytes>10*1024*1024{return Err("Arquivo excede o limite de 10 MB".into())}
 let content=if ext=="pdf"{
  let output=Command::new("pdftotext").arg("-layout").arg(path).arg("-").output().map_err(|_|"PDF requer o utilitário pdftotext (Poppler) instalado no sistema".to_string())?;
  if !output.status.success(){return Err("Não foi possível extrair texto do PDF".into())}
  String::from_utf8_lossy(&output.stdout).to_string()
 }else{fs::read_to_string(path).map_err(|e|format!("Falha ao ler texto UTF-8: {e}"))?};
 if content.trim().is_empty(){return Err("Documento sem texto extraível".into())}
 Ok((kind.into(),content))
}
#[tauri::command]
pub fn add_library_folder(database:State<'_,Database>,path:String)->Result<(),String>{
 let p=PathBuf::from(&path);if !p.is_dir(){return Err("Selecione uma pasta existente.".into())}
 let canonical=p.canonicalize().map_err(|e|e.to_string())?;
 database.add_watched_folder(canonical.to_string_lossy().as_ref()).map_err(|e|e.to_string())
}
#[tauri::command]
pub fn list_library_folders(database:State<'_,Database>)->Result<Vec<String>,String>{database.watched_folders().map_err(|e|e.to_string())}
#[tauri::command]
pub fn index_library(database:State<'_,Database>)->Result<IndexReport,String>{
 let folders=database.watched_folders().map_err(|e|e.to_string())?;
 let mut report=IndexReport{scanned:0,indexed:0,skipped:0,errors:vec![]};
 for folder in folders { for entry in WalkDir::new(&folder).follow_links(false).max_depth(12).into_iter().filter_map(Result::ok) {
  if !entry.file_type().is_file(){continue}
  report.scanned+=1;
  match read_supported(entry.path()){
   Ok((kind,content))=>{let bytes=fs::metadata(entry.path()).map(|m|m.len() as i64).unwrap_or(0);let mut hasher=Sha256::new();hasher.update(content.as_bytes());let hash=hex::encode(hasher.finalize());let name=entry.file_name().to_string_lossy().to_string();let path=entry.path().to_string_lossy().to_string();
    match database.index_document(&path,&name,&kind,&hash,bytes,&content){Ok(_)=>report.indexed+=1,Err(e)=>report.errors.push(format!("{path}: {e}"))}
   },
   Err(e) if e=="Formato não suportado"=>report.skipped+=1,
   Err(e)=>{report.skipped+=1;if report.errors.len()<100{report.errors.push(format!("{}: {e}",entry.path().display()))}}
  }
 }}
 Ok(report)
}
