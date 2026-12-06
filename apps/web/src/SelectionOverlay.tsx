import {useEffect, useRef, useState} from 'react';
import type {PointerEvent as ReactPointerEvent} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {getCurrentWindow} from '@tauri-apps/api/window';
import {X, ScanSearch, Maximize2, Check} from 'lucide-react';

type Rect = {x:number;y:number;width:number;height:number};
type DragAction = 'draw'|'move'|'resize'|null;

export default function SelectionOverlay(){
  const [rect,setRect]=useState<Rect|null>(null);
  const [dragging,setDragging]=useState(false);
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState('');
  const action=useRef<DragAction>(null);
  const origin=useRef<{x:number;y:number}|null>(null);
  const initialRect=useRef<Rect|null>(null);
  const surface=useRef<HTMLDivElement>(null);

  useEffect(()=>{
    const onKey=(event:KeyboardEvent)=>{if(event.key==='Escape')void getCurrentWindow().close();};
    window.addEventListener('keydown',onKey);
    return()=>window.removeEventListener('keydown',onKey);
  },[]);

  const point=(event:ReactPointerEvent<HTMLElement>)=>{
    const bounds=surface.current?.getBoundingClientRect();
    return {x:Math.max(0,Math.min(event.clientX-(bounds?.left??0),bounds?.width??window.innerWidth)),y:Math.max(0,Math.min(event.clientY-(bounds?.top??0),bounds?.height??window.innerHeight))};
  };
  const start=(event:ReactPointerEvent<HTMLDivElement>)=>{
    if((event.target as HTMLElement).closest('button,.selection-rect'))return;
    event.currentTarget.setPointerCapture(event.pointerId);
    const p=point(event);
    action.current='draw';origin.current=p;initialRect.current=null;
    setRect({x:p.x,y:p.y,width:0,height:0});setDragging(true);setError('');
  };
  const beginMove=(event:ReactPointerEvent<HTMLDivElement>)=>{
    if((event.target as HTMLElement).closest('button'))return;
    event.stopPropagation();event.currentTarget.setPointerCapture(event.pointerId);
    action.current='move';origin.current=point(event);initialRect.current=rect;
  };
  const beginResize=(event:ReactPointerEvent<HTMLButtonElement>)=>{
    event.preventDefault();event.stopPropagation();event.currentTarget.setPointerCapture(event.pointerId);
    action.current='resize';origin.current=point(event);initialRect.current=rect;
  };
  const move=(event:ReactPointerEvent<HTMLDivElement>)=>{
    const mode=action.current,p=point(event),o=origin.current;
    if(!mode||!o)return;
    if(mode==='draw'){
      setRect({x:Math.min(o.x,p.x),y:Math.min(o.y,p.y),width:Math.abs(p.x-o.x),height:Math.abs(p.y-o.y)});
      return;
    }
    const startRect=initialRect.current;if(!startRect)return;
    const dx=p.x-o.x,dy=p.y-o.y;
    if(mode==='move'){
      setRect({...startRect,x:Math.max(0,Math.min(window.innerWidth-startRect.width,startRect.x+dx)),y:Math.max(0,Math.min(window.innerHeight-startRect.height,startRect.y+dy))});
    }else{
      setRect({...startRect,width:Math.max(4,Math.min(window.innerWidth-startRect.x,startRect.width+dx)),height:Math.max(4,Math.min(window.innerHeight-startRect.y,startRect.height+dy))});
    }
  };
  const endPointer=()=>{action.current=null;origin.current=null;initialRect.current=null;setDragging(false);};
  const capture=async()=>{
    if(!rect||rect.width<4||rect.height<4){setError('Draw a selection at least 4 × 4 pixels.');return;}
    setBusy(true);setError('');
    try{await invoke('complete_selection',{region:rect});await getCurrentWindow().close();}
    catch(reason){setError(String(reason));setBusy(false);await getCurrentWindow().show();}
  };
  return <main className="selection-screen" ref={surface} onPointerDown={start} onPointerMove={move} onPointerUp={endPointer} onPointerCancel={endPointer}>
    <div className="selection-instructions"><span className="selection-logo"><ScanSearch size={17}/></span><div><b>Select an area to explore</b><small>Drag to draw · Drag inside to move · Corner handle to resize · Esc to cancel</small></div><button aria-label="Cancel selection" onClick={()=>void getCurrentWindow().close()}><X size={18}/></button></div>
    {rect&&<div className="selection-rect" onPointerDown={beginMove} style={{left:rect.x,top:rect.y,width:rect.width,height:rect.height,cursor:dragging?'grabbing':'move'}}>
      <span className="selection-size">{Math.round(rect.width)} × {Math.round(rect.height)}</span>
      <button className="selection-resize-handle" aria-label="Resize selection" title="Drag to resize" onPointerDown={beginResize}><Maximize2 size={12}/></button>
    </div>}
    <div className="selection-bottom"><span>{rect?'Adjust the rectangle, then capture it.':'Drag anywhere to draw a selection.'}{error&&<small className="selection-error">{error}</small>}</span><div><button className="selection-cancel" onClick={()=>void getCurrentWindow().close()}>Cancel</button><button className="selection-confirm" disabled={!rect||rect.width<4||rect.height<4||busy} onClick={()=>void capture()}><Check size={14}/>{busy?'Capturing…':'Capture region'}</button></div></div>
  </main>;
}
