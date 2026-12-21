import Link from "next/link";
import Image from "next/image";
import {WasherMark} from "@/components/washer-mark";
import {ArrowUpRight,PackageOpen,Search} from "lucide-react";
import {Button,ButtonLink} from "@/components/ui/button";
import {EmptyState} from "@/components/ui/empty-state";
import {getDomains,searchProducts} from "@/lib/api";
import {ProductCard} from "@/components/product-card";

const categoryImages:Record<string,string>={
  "skin-body":"/images/categories/skin-body.webp",
  "oral-dental":"/images/categories/oral-dental.webp",
  "womens-menstrual":"/images/categories/womens-menstrual.webp",
  "mens-grooming":"/images/categories/mens-grooming.webp",
  "sexual-health":"/images/categories/sexual-health.webp",
  "eye-optic":"/images/categories/eye-optic.webp",
  "ear-hearing":"/images/categories/ear-hearing.webp",
  "nose-respiratory":"/images/categories/nose-respiratory.webp",
  "hair-scalp":"/images/categories/hair-scalp.webp",
  "hand-nail":"/images/categories/hand-nail.webp",
  "baby-child":"/images/categories/baby-child.webp",
  "home-sanitation":"/images/categories/home-sanitation.webp"
};

export default async function HomePage(){
  const [domains,products]=await Promise.all([getDomains(),searchProducts({limit:8})]);
  return <>
    <section className="hero-section">
      <div className="shell hero-grid">
        <div className="hero-copy-block">
          <p className="eyebrow hero-eyebrow"><span className="eyebrow-dot"/> EVERYDAY CARE, THOUGHTFULLY FOUND</p>
          <h1>Make room for <em>feeling good.</em></h1>
          <p className="hero-description">Shop hygiene and personal-care essentials from local businesses.</p>
          <form className="search-form search-form-large" action="/discover" role="search">
            <Search size={18} aria-hidden="true"/>
            <label className="sr-only" htmlFor="home-search">Search everyday care</label>
            <input id="home-search" name="q" placeholder="What are you looking for today?"/>
            <Button type="submit" size="md">Search</Button>
          </form>
          <p><Link className="text-link" href="/services">Browse local services and appointments</Link></p>
        </div>
        <div className="hero-photo">
          <Image
            src="/images/laundry-hero.webp"
            alt="A person loading laundry into a bright, white front-loading washing machine."
            fill
            priority
            sizes="(max-width: 720px) 100vw, 48vw"
          />
        </div>
      </div>
      <div className="shell hero-bottom"><span>KAMPALA, UGANDA</span></div>
    </section>

    <section className="shell section-block">
      <div className="section-heading">
        <div>
          <p className="eyebrow">SHOP BY CATEGORY</p>
          <h2>Explore care.</h2>
        </div>
        <Link className="text-link" href="/discover">Explore everything</Link>
      </div>
      {domains.length ? <div className="category-grid">
        {domains.slice(0,8).map((domain,index)=>{
          const photo=categoryImages[domain.slug];
          return <Link
            className={"category-tile photo-category-tile tone-"+["ice","water","glacier","cloud","frost","tide"][index%6]}
            href={"/discover?domain="+encodeURIComponent(domain.slug)}
            key={domain.id}
          >
            {photo ? <span className="category-photo">
              <Image src={photo} alt="" fill sizes="(max-width: 720px) 46vw, (max-width: 1000px) 30vw, 22vw"/>
            </span> : <span className="category-symbol"><PackageOpen size={20}/></span>}
            <span className="category-copy">
              <span className="category-title">{domain.name}</span>
              <span className="category-blurb">{domain.blurb||"Explore everyday essentials."}</span>
            </span>
            <ArrowUpRight className="tile-arrow" size={16} aria-hidden="true"/>
          </Link>;
        })}
      </div> : <div className="soft-empty">
        <span><PackageOpen size={21}/></span>
        <div>
          <strong>Our care categories are being prepared.</strong>
          <p>Come back soon as local specialists and shops join the marketplace.</p>
        </div>
      </div>}
    </section>

    <section className="product-feature-section">
      <div className="shell section-block">
        <div className="section-heading">
          <div>
            <p className="eyebrow">FROM LOCAL SHOPS</p>
            <h2>Everyday essentials.</h2>
          </div>
          <Link className="text-link" href="/discover">Shop all products</Link>
        </div>
        {products.length ? <div className="product-grid">
          {products.slice(0,4).map(item=><ProductCard product={item} key={item.product_id}/>)}
        </div> : <EmptyState
          className="catalogue-empty"
          icon={<PackageOpen size={28}/>}
          title="Good things are on their way."
          description="Verified local shops and their products will appear here as soon as they are ready."
          action={{label:"Become a shop partner",href:"/shop",variant:"outline"}}
        />}
      </div>
    </section>

    <section className="shell section-block care-section">
      <div className="care-panel">
        <div className="care-panel-art">
          <div className="care-circle"><WasherMark/></div>
          <span className="care-art-caption">CARE, WITH CONFIDENCE</span>
        </div>
        <div className="care-panel-copy">
          <p className="eyebrow">SPECIALIST CARE</p>
          <h2>Talk to a specialist.</h2>
          <p>Browse profiles and find the right support.</p>
          <ButtonLink variant="light" href="/specialists">Meet our specialists</ButtonLink>
        </div>
      </div>
    </section>

  </>;
}
