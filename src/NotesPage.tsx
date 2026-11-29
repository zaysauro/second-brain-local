import{useEffect,useMemo,useState}from"react";
import{invoke}from"@tauri-apps/api/core";
import{FilePlus,Save,Trash2,Search,FileText,AlertTriangle,Link2}from"lucide-react";
type Note={id:string;title:string;kind:string;content:string;created_at:string};
export default function NotesPage(){
 const[notes,setNotes]=useState<Note[]>([]),[selected,setSelected]=useState<string|null>(null),[title,setTitle]=useState(""),[content,setContent]=useState(""),[query,setQuery]=useState(""),[busy,setBusy]=useState(false),[dirty,setDirty]=useState(false),[error,setError]=useState(""),[saved,setSaved]=useState("");
 const active=notes.find(n=>n.id===selected);const readOnly=Boolean(selected?.startsWith("document-"));
 const filtered=useMemo(()=>notes.filter(n=>n.title.toLowerCase().includes(query.toLowerCase())||n.content.toLowerCase().includes(query.toLowerCase())),[notes,query]);
 const load=async()=>{try{const all=await invoke<Note[]>("list_notes");setNotes(all);if(!selected&&all.length){setSelected(all[0].id);setTitle(all[0].title);setContent(all[0].content)}}catch(e){setError(String(e))}};
 useEffect(()=>{void load()},[]);
 const choose=(note:Note)=>{if(dirty&&!window.confirm("Descartar alterações não salvas?"))return;setSelected(note.id);setTitle(note.title);setContent(note.content);setDirty(false);setError("");setSaved("")};
 const create=()=>{if(dirty&&!window.confirm("Descartar alterações não salvas?"))return;setSelected(null);setTitle("Nova nota");setContent("# Nova nota\n\n");setDirty(true);setSaved("")};
 const save=async()=>{if(!title.trim()){setError("Informe um título.");return}setBusy(true);setError("");try{const note=await invoke<Note>("save_note",{id:selected,title,content});setSelected(note.id);setNotes(old=>[note,...old.filter(n=>n.id!==note.id)]);setDirty(false);setSaved("Salvo no banco local")}catch(e){setError(String(e))}finally{setBusy(false)}};
 const remove=async()=>{if(!selected||selected.startsWith("document-"))return;if(!window.confirm("Apagar esta nota e suas conexões? Esta ação não pode ser desfeita."))return;setBusy(true);try{await invoke("delete_note",{id:selected});setNotes(old=>old.filter(n=>n.id!==selected));setSelected(null);setTitle("");setContent("");setDirty(false)}catch(e){setError(String(e))}finally{setBusy(false)}};
 return <div className="content notes-page"><div className="heading"><div><label>EDITOR LOCAL</label><h1>Notas Markdown</h1><p>Escreva, conecte ideias com [[wiki-links]] e salve tudo no SQLite local.</p></div><button className="primary-btn" onClick={create}><FilePlus size={15}/> Nova nota</button></div>
 <div className="notes-workspace"><aside className="notes-list"><div className="notes-search"><Search size={15}/><input value={query} onChange={e=>setQuery(e.target.value)} placeholder="Buscar notas"/></div>{filtered.map(n=><button key={n.id} className={selected===n.id?"note-item selected":"note-item"} onClick={()=>choose(n)}><FileText size={16}/><span><b>{n.title}</b><small>{n.content.slice(0,72).replace(/\s+/g," ")}</small></span></button>)}{filtered.length===0&&<div className="empty"><FileText size={22}/><span>Nenhuma nota encontrada.</span></div>}</aside>
 <section className="note-editor"><div className="note-editor-toolbar"><span>{dirty?"Alterações não salvas":saved||"SQLite local"}</span><div><button className="ghost-btn" onClick={()=>void remove()} disabled={!selected||selected.startsWith("document-")||busy}><Trash2 size={14}/> Excluir</button><button className="primary-btn" onClick={()=>void save()} disabled={busy||!dirty||readOnly}><Save size={14}/> {busy?"Salvando…":"Salvar nota"}</button></div></div>
 <input className="note-title-input" disabled={readOnly} value={title} onChange={e=>{setTitle(e.target.value);setDirty(true)}} placeholder="Título da nota" maxLength={160}/>
 <textarea className="markdown-editor" disabled={readOnly} value={content} onChange={e=>{setContent(e.target.value);setDirty(true)}} placeholder={"# Minha ideia\n\nEscreva em Markdown...\n\nConecte outra nota usando [[Nome da nota]]."}/>
 <div className="note-editor-footer">{readOnly&&<b>Documento importado — somente leitura</b>}<span><Link2 size={13}/> [[wikilinks]] criam conexões quando o destino existe</span><span>{content.length.toLocaleString("pt-BR")} caracteres</span></div>
 </section></div>{error&&<div className="notice"><AlertTriangle size={15}/>{error}</div>}
 </div>
}