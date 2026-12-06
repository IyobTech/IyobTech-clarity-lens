import {useEffect,useState} from 'react';
import {Download,ExternalLink,ShieldCheck,Clock3} from 'lucide-react';

type Asset={name:string;browser_download_url:string;size:number};
type Release={tag_name:string;name:string;html_url:string;published_at:string;assets:Asset[]};

export default function DownloadCenter(){
  const [release,setRelease]=useState<Release|null>(null);
  const [status,setStatus]=useState<'loading'|'available'|'coming-soon'|'error'>('loading');
  useEffect(()=>{
    const controller=new AbortController();
    fetch('https://api.github.com/repos/IyobTech/IyobTech-clarity-lens/releases/latest',{headers:{Accept:'application/vnd.github+json'},signal:controller.signal})
      .then(async response=>{if(response.status===404){setStatus('coming-soon');return null;}if(!response.ok)throw new Error('Release service is temporarily unavailable.');return response.json() as Promise<Release>;})
      .then(data=>{if(!data)return;const installers=(data.assets||[]).filter(asset=>/\.(exe|msi)$/i.test(asset.name));if(installers.length===0){setStatus('coming-soon');return;}setRelease({...data,assets:installers});setStatus('available');})
      .catch(error=>{if(!(error instanceof Error)||error.name!=='AbortError')setStatus('error');});
    return()=>controller.abort();
  },[]);
  return <section className="download-center wrap section" id="download">
    <div className="eyebrow">WINDOWS DESKTOP APP</div>
    <h2>Get Clarity Lens.</h2>
    <p className="sub">The website is hostable independently. The desktop installer will appear here only after a real GitHub Release publishes a Windows package.</p>
    <div className="download-card">
      <div className="download-icon"><Download/></div>
      <div className="download-copy">
        <b>Clarity Lens for Windows</b>
        <span>Windows 10 / 11 · Tauri desktop app</span>
        {status==='loading'&&<small><Clock3 size={13}/> Checking published releases…</small>}
        {status==='coming-soon'&&<small>Installer not published yet. Follow the repository for verified release updates.</small>}
        {status==='error'&&<small>Could not check GitHub Releases right now. Visit the releases page directly.</small>}
        {status==='available'&&release&&<small>Version {release.tag_name} · Published {new Date(release.published_at).toLocaleDateString()}</small>}
      </div>
      <div className="download-actions">
        {status==='available'&&release?.assets.map(asset=><a className="button" key={asset.name} href={asset.browser_download_url}><Download size={15}/>{asset.name} ({(asset.size/1024/1024).toFixed(1)} MB)</a>)}
        {status!=='available'&&<a className="button" href="https://github.com/IyobTech/IyobTech-clarity-lens/releases" target="_blank" rel="noreferrer">View releases <ExternalLink size={15}/></a>}
      </div>
    </div>
    <p className="download-note"><ShieldCheck size={14}/> Downloads are linked directly to GitHub Release assets. No installer or compatibility with protected exam environments is implied.</p>
  </section>;
}
