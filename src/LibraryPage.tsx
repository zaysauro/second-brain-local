import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderPlus, RefreshCw, FileText, AlertTriangle, ScanSearch } from "lucide-react";

type Report = { scanned:number; indexed:number; skipped:number; errors:string[] };
export default function LibraryPage() {
 const [folders,setFolders]=useState<string[]>([]);
 const [path,setPath]=useState("");
 const [report,setReport]=useState<Report|null>(null);
 const [busy,setBusy]=useState(false);
 const [error,setError]=useState("");
 const [embeddingModel,setEmbeddingModel]=useState("nomic-embed-text");
 const [embedded,setEmbedded]=useState<number|null>(null);
 const load=async()=>{try{setFolders(await invoke<string[]>("list_library_folders"))}catch(e){setError(String(e))}};
 useEffect(()=>{void load();const timer=window.setInterval(()=>{void invoke<Report>("index_library").then(setReport).catch(e=>setError(String(e)))},60_000);return()=>window.clearInterval(timer)},[]);
 const add=async()=>{setBusy(true);setError("");try{await invoke("add_library_folder",{path});setPath("");await load()}catch(e){setError(String(e))}finally{setBusy(false)}};
 const scan=async()=>{setBusy(true);setError("");try{setReport(await invoke<Report>("index_library"))}catch(e){setError(String(e))}finally{setBusy(false)}};
 const embed=async()=>{setBusy(true);setError("");try{setEmbedded(await invoke<number>("embed_pending_documents",{model:embeddingModel}))}catch(e){setError(String(e))}finally{setBusy(false)}};
 return <div className="content">
  <div className="heading"><div><label>BIBLIOTECA LOCAL</label><h1>Documentos</h1><p>Adicione pastas locais para indexar notas e documentos sem enviar arquivos para a nuvem.</p></div><div className="library-actions"><button className="ghost-btn" onClick={()=>void embed()} disabled={busy}><ScanSearch size={15}/> Gerar embeddings</button><button className="primary-btn" onClick={()=>void scan()} disabled={busy}><RefreshCw size={15}/> {busy?"Processando…":"Indexar pastas"}</button></div></div>
  <div className="panel library-panel"><b>Pastas monitoradas para indexação</b><small>As pastas ficam registradas localmente. A varredura é iniciada manualmente; os arquivos originais nunca são movidos ou apagados.</small>
   <div className="folder-add"><input value={path} onChange={e=>setPath(e.target.value)} placeholder="/Users/seu-usuario/Documents/SecondBrain"/><button className="primary-btn" disabled={busy||!path.trim()} onClick={()=>void add()}><FolderPlus size={15}/> Adicionar pasta</button></div>
   {folders.length?folders.map(p=><div className="folder-row" key={p}><FolderPlus size={16}/><span>{p}</span></div>):<div className="empty"><FileText size={24}/><b>Nenhuma pasta adicionada</b><span>Informe o caminho de uma pasta do Mac acima.</span></div>}
  </div>
  <div className="panel library-panel"><b>Busca semântica</b><small>Gere vetores locais com um modelo de embeddings do Ollama. O chat usa similaridade por cosseno quando os embeddings estão disponíveis.</small><div className="folder-add"><label>Modelo de embeddings<input value={embeddingModel} onChange={e=>setEmbeddingModel(e.target.value)}/></label><button className="ghost-btn" onClick={()=>void embed()} disabled={busy}><ScanSearch size={15}/> Gerar embeddings</button></div><small>Instale o modelo com: ollama pull nomic-embed-text</small>{embedded!==null&&<p>{embedded} embeddings gerados usando {embeddingModel}.</p>}</div>
  {report&&<div className="panel library-panel"><b>Resultado da indexação</b><div className="metrics"><article className="metric"><strong>{report.scanned}</strong><span>Arquivos verificados</span></article><article className="metric"><strong>{report.indexed}</strong><span>Indexados</span></article><article className="metric"><strong>{report.skipped}</strong><span>Ignorados</span></article></div>{report.errors.length>0&&<div className="notice"><AlertTriangle size={16}/><div>{report.errors.slice(0,12).map((e,i)=><p key={i}>{e}</p>)}</div></div>}</div>}
  {error&&<div className="notice"><AlertTriangle size={16}/>{error}</div>}
  <div className="notice">Formatos suportados: Markdown, TXT, RST e PDF (PDF exige pdftotext/Poppler). Limite atual: 10 MB por arquivo. Links Markdown [[nota]] são convertidos em conexões do grafo quando o destino já foi indexado.</div>
 </div>
}