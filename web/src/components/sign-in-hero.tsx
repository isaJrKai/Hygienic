"use client";

import {useEffect,useState} from "react";

const photos=[
  {src:"https://images.pexels.com/photos/5198870/pexels-photo-5198870.jpeg?auto=compress&cs=tinysrgb&w=1600",alt:"An adult washing their hands with soap under running water.",credit:"Omotayo Tajudeen",href:"https://www.pexels.com/photo/crop-black-person-washing-hands-in-sink-5198870/",position:"center center"},
  {src:"https://images.pexels.com/photos/5938539/pexels-photo-5938539.jpeg?auto=compress&cs=tinysrgb&w=1600",alt:"An adult woman in a blue-toned spa setting applying skincare.",credit:"Sora Shimazaki",href:"https://www.pexels.com/photo/calm-african-american-female-in-bathrobe-touching-face-against-blue-background-5938539/",position:"center 34%"},
  {src:"https://images.pexels.com/photos/6620839/pexels-photo-6620839.jpeg?auto=compress&cs=tinysrgb&w=1600",alt:"An adult woman holding a tray of personal-care and spa products.",credit:"Monstera Production",href:"https://www.pexels.com/photo/crop-black-woman-with-skincare-products-6620839/",position:"center 34%"}
] as const;

const storageKey="hygienic.signin.hero.last-photo";

export function SignInHero(){
  const [active,setActive]=useState(0);

  useEffect(()=>{
    let previous=-1;
    try{
      const stored=window.localStorage.getItem(storageKey);
      if(stored!==null){
        const parsed=Number(stored);
        if(Number.isInteger(parsed)&&parsed>=0&&parsed<photos.length) previous=parsed;
      }
    }catch{previous=-1;}

    const candidates=photos.map((_,index)=>index).filter(index=>index!==previous);
    const next=candidates[Math.floor(Math.random()*candidates.length)]??0;
    setActive(next);
    try{window.localStorage.setItem(storageKey,String(next));}catch{/* Storage is optional. */}
  },[]);

  return <section className="auth-aside" aria-label="Hygienic personal care and everyday hygiene">
    {photos.map((photo,index)=>(
      <img key={photo.src} className={`auth-hero-photo${active===index?" is-active":""}`} src={photo.src}
        alt={active===index?photo.alt:""} aria-hidden={active!==index} style={{objectPosition:photo.position}}
        loading="eager" decoding="async"/>
    ))}
    <span className="auth-aside-accessible">{photos[active].alt}</span>
    <div className="auth-photo-credit">
      Photo by <a href={photos[active].href} target="_blank" rel="noreferrer">{photos[active].credit} on Pexels</a>
      <span aria-hidden="true"> · </span>
      <a href="https://www.pexels.com/" target="_blank" rel="noreferrer">Photos provided by Pexels</a>
    </div>
  </section>;
}
