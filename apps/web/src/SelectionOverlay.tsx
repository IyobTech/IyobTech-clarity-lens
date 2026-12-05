import {useEffect, useRef, useState} from 'react';
import type {PointerEvent as ReactPointerEvent} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {getCurrentWindow} from '@tauri-apps/api/window';
import {X, ScanSearch} from 'lucide-react';

type Rect = {x:number;y:number;width:number;height:number};

export default function SelectionOverlay(){
  const [rect,setRect]=useState<Rect|null>(null);
  const [dragging,setDragging]=useState(false);
  const origin=useRef<{x:number;y:number}|null>(null);
  const surface=useRef<HTMLDivElement>(null);

  useEffect(()=>{
    const onKey=(event:KeyboardEvent)=>{if(event.key==='Escape') void getCurrentWindow().close();};
    window.addEventListener('keydown',onKey);
    return ()=>window.removeEventListener('keydown',onKey);
  },[]);

  const point=(event:ReactPointerEvent<HTMLDivElement>)=>{
    const bounds=surface.current?.getBoundingClientRect();
    return {x:Math.max(0,Math.min(event.clientX-(bounds?.left??0),bounds?.width??window.innerWidth)),y:Math.max(0,Math.min(event.clientY-(bounds?.top??0),bounds?.height??window.innerHeight))};
  };
  const start=(event:ReactPointerEvent<HTMLDivElement>)=>{
    if((event.target as HTMLElement).closest('button')) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    origin.current=point(event);setRect({x:origin.current.x,y:origin.current.y,width:0,height:0});setDragging(true);
  };
  const move=(event:ReactPointerEvent<HTMLDivElement>)=>{
    if(!dragging||!origin.current)return;
    const p=point(event),o=origin.current;
    setRect({x:Math.min(o.x,p.x),y:Math.min(o.y,p.y),width:Math.abs(p.x-o.x),height:Math.abs(p.y-o.y)});
  };
  const finish=async()=>{
    if(!rect||rect.width<4||rect.height<4){setDragging(false);origin.current=null;setRect(null);return;}
    try{await invoke('complete_selection',{region:rect});await getCurrentWindow().close();}
    catch(error){console.error('Could not capture selected region',error);setDragging(false);await getCurrentWindow().show();}
  };
  return <main className="selection-screen" ref={surface} onPointerDown={start} onPointerMove={move} onPointerUp={()=>{if(dragging)void finish();}}>
    <div className="selection-instructions"><span className="selection-logo"><ScanSearch size={17}/></span><div><b>Select an area to explore</b><small>Drag around a region · Esc to cancel</small></div><button aria-label="Cancel selection" onClick={()=>void getCurrentWindow().close()}><X size={18}/></button></div>
    {rect&&<div className="selection-rect" style={{left:rect.x,top:rect.y,width:rect.width,height:rect.height}}><span className="selection-size">{Math.round(rect.width)} × {Math.round(rect.height)}</span></div>}
    <div className="selection-bottom">Your selection stays on this device until you choose an action.</div>
  </main>;
}
