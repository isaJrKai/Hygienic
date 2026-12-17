import Link from "next/link";
import type {ReactNode} from "react";
import {ArrowUpRight,Baby,Check,Droplet,Hand,Heart,House,MapPin,PackageOpen,Scissors,Search,ShieldCheck,Smile,Waves,Droplets} from "lucide-react";
import {WasherMark} from "@/components/washer-mark";
import {Button,ButtonLink} from "@/components/ui/button";
import {EmptyState} from "@/components/ui/empty-state";
import {getDomains,searchProducts} from "@/lib/api";
import {ProductCard} from "@/components/product-card";
const tones=["ice","water","glacier","cloud","frost","tide"];
const symbols:Record<string,ReactNode>={"skin-body":<Droplet/>,"oral-dental":<Smile/>,"womens-menstrual":<Heart/>,"mens-grooming":<Scissors/>,"hair-scalp":<Waves/>,"hand-nail":<Hand/>,"baby-child":<Baby/>,"home-sanitation":<House/>};
export default async function HomePage(){
 const [domains,products]=await Promise.all([getDomains(),searchProducts({limit:8})]);
 return <>
 <section className="hero-section"><div className="shell hero-grid"><div className="hero-copy-block">
 <p className="eyebrow hero-eyebrow"><span className="eyebrow-dot"/> EVERYDAY CARE, THOUGHTFULLY FOUND</p>
 <h1>Make room for <em>feeling good.</em></h1><p className="hero-description">Hygiene and personal care essentials, from people who care about getting the details right.</p>
 <form className="search-form search-form-large" action="/discover" role="search"><Search size={18} aria-hidden="true"/><label className="sr-only" htmlFor="home-search">Search everyday care</label><input id="home-search" name="q" placeholder="What are you looking for today?"/><Button type="submit" size="md">Search</Button></form>
 <div className="hero-assurance"><span><Check size={13} aria-hidden="true"/> Thoughtful essentials</span><span><Check size={13} aria-hidden="true"/> Trusted local shops</span></div></div>
 <div className="hero-art" aria-label="Illustration of a precision-clean washing machine with flowing water"><div className="washer-halo"/><div className="washer-orbit washer-orbit-a"/><div className="washer-orbit washer-orbit-b"/><div className="washer-unit"><div className="washer-top"><span className="washer-brand">HYG / 01</span><span className="washer-controls"><i/><b/></span></div><div className="washer-panel"><div className="washer-cycle"><small>CARE CYCLE</small><strong>PURE RINSE</strong></div><div className="washer-dial"/></div><div className="washer-door"><div className="washer-door-glass"><div className="washer-water"/><div className="washer-ripple"/></div></div></div><div className="water-note"><Droplets size={16} aria-hidden="true"/> WATER-CLEAN FEELING</div></div></div>
 <div className="shell hero-bottom"><span>CONSIDERED CARE FOR EVERY BODY</span><span className="hero-bottom-line"/><span>KAMPALA, UGANDA</span></div></section>
 <section className="shell section-block"><div className="section-heading"><div><p className="eyebrow">FIND YOUR EVERYDAY</p><h2>Care starts here.</h2><p className="section-intro">Explore the little things that make a difference.</p></div><Link className="text-link" href="/discover">Explore everything</Link></div>
 {domains.length?<div className="category-grid">{domains.slice(0,8).map((domain,index)=><Link className={"category-tile tone-"+tones[index%tones.length]} href={"/discover?domain="+encodeURIComponent(domain.slug)} key={domain.id}><span className="category-symbol">{symbols[domain.slug]||<Droplet/>}</span><span className="category-title">{domain.name}</span><span className="category-blurb">{domain.blurb||"Explore everyday essentials."}</span><ArrowUpRight className="tile-arrow" size={16} aria-hidden="true"/></Link>)}</div>:<div className="soft-empty"><span><PackageOpen size={21}/></span><div><strong>Our care categories are being prepared.</strong><p>Come back soon as local specialists and shops join the marketplace.</p></div></div>}</section>
 <section className="product-feature-section"><div className="shell section-block"><div className="section-heading"><div><p className="eyebrow">THE GOOD STUFF</p><h2>Essentials worth knowing.</h2><p className="section-intro">Real products from approved shops. No guesswork.</p></div><Link className="text-link" href="/discover">Shop all products</Link></div>
 {products.length?<div className="product-grid">{products.slice(0,4).map(item=><ProductCard product={item} key={item.product_id}/>)}</div>:<EmptyState className="catalogue-empty" icon={<PackageOpen size={28}/>} title="Good things are on their way." description="Verified local shops and their products will appear here as soon as they are ready." action={{label:"Become a shop partner",href:"/shop",variant:"outline"}}/>}</div></section>
 <section className="shell section-block care-section"><div className="care-panel"><div className="care-panel-art">
  <div className="care-photo-stack" role="group" aria-label="Everyday hygiene and personal-care photography">
   <figure className="care-photo care-photo-main"><img src="https://images.pexels.com/photos/4308205/pexels-photo-4308205.jpeg?auto=compress&cs=tinysrgb&w=1100" alt="Hands lathered with soap for thorough cleaning." width={1100} height={734} loading="lazy"/></figure>
   <figure className="care-photo care-photo-side"><img src="https://images.pexels.com/photos/6690915/pexels-photo-6690915.jpeg?auto=compress&cs=tinysrgb&w=650" alt="Body-care tools arranged on a light surface." width={650} height={975} loading="lazy"/></figure>
   <figure className="care-photo care-photo-side"><img src="https://images.pexels.com/photos/3958548/pexels-photo-3958548.jpeg?auto=compress&cs=tinysrgb&w=650" alt="A menstrual-care product presented on a neutral surface." width={650} height={975} loading="lazy"/></figure>
   <span className="care-photo-stamp" aria-label="Hygienic"><WasherMark/></span>
  </div>
  <span className="care-art-caption">CARE, WITH CONFIDENCE</span>
 </div><div className="care-panel-copy"><p className="eyebrow">WHEN YOU NEED A LITTLE GUIDANCE</p><h2>Good care is personal.</h2><p>Find qualified specialists for private, thoughtful guidance. A little reassurance can make all the difference.</p><ButtonLink variant="light" href="/specialists">Meet our specialists</ButtonLink></div></div></section>
 <section className="shell promise-strip"><div><span className="promise-icon"><ShieldCheck size={18}/></span><strong>Carefully considered</strong><p>Products organised around everyday wellbeing.</p></div><div><span className="promise-icon"><MapPin size={18}/></span><strong>Closer to home</strong><p>Discover local shops and independent providers.</p></div><div><span className="promise-icon"><Heart size={18}/></span><strong>Privacy with dignity</strong><p>Thoughtful experiences for personal needs.</p></div></section></>;
}