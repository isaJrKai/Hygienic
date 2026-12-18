import Link from "next/link";
import {Menu,ShoppingBag} from "lucide-react";
import {ButtonLink} from "@/components/ui/button";
import {WasherMark} from "@/components/washer-mark";
import {getDomains} from "@/lib/api";

export async function SiteHeader(){
 const domains=await getDomains();
 const skinBody=domains.find(domain=>{
  const name=domain.name.toLowerCase();
  return name.includes("skin")&&name.includes("body");
 });
 const featuredCategory=skinBody?<Link href={"/discover?domain="+encodeURIComponent(skinBody.slug)}>{skinBody.name}</Link>:null;
 return <header className="site-header"><div className="shell header-inner">
  <Link href="/" className="brand" aria-label="Hygienic home"><span className="brand-mark"><WasherMark/></span><span>Hygienic</span></Link>
  <nav className="desktop-nav" aria-label="Main navigation">
   <Link href="/discover">Shop</Link>{featuredCategory}
   <Link href="/specialists">Specialists</Link><Link href="/shop">For shops &amp; specialists</Link>
  </nav>
  <div className="header-actions">
   <Link className="header-link account-link" href="/account">Account</Link>
   <Link className="bag-link" href="/cart"><ShoppingBag aria-hidden="true" size={19} strokeWidth={1.8}/><span>Bag</span></Link>
   <ButtonLink className="header-signin" href="/sign-in" variant="outline" size="sm">Sign in</ButtonLink>
  </div>
  <details className="mobile-nav">
   <summary><span>Menu</span><Menu aria-hidden="true" size={17} strokeWidth={1.8}/></summary>
   <nav className="mobile-nav-panel" aria-label="Mobile navigation">
    <Link href="/discover">Shop</Link>{featuredCategory}<Link href="/account">Account</Link>
    <Link href="/specialists">Specialists</Link><Link href="/shop">For shops &amp; specialists</Link>
   </nav>
  </details>
 </div></header>;
}

export function SiteFooter(){
 return <footer className="site-footer"><div className="shell footer-top">
  <div className="footer-brand-block"><Link href="/" className="brand brand-light"><span className="brand-mark"><WasherMark/></span><span>Hygienic</span></Link><p>Good care begins with the right things, made easier to find.</p><span className="footer-location">Made for everyday life in Kampala.</span></div>
  <div className="footer-column"><h3>Explore</h3><Link href="/discover">Shop all</Link><Link href="/specialists">Specialist care</Link></div>
  <div className="footer-column"><h3>Your account</h3><Link href="/sign-in">Sign in</Link><Link href="/account">Account &amp; orders</Link><Link href="/cart">Shopping bag</Link></div>
  <div className="footer-column"><h3>For shops &amp; specialists</h3><Link href="/shop">Sell on Hygienic</Link><Link href="/specialists">Specialist network</Link></div>
 </div><div className="shell footer-bottom"><span>© {new Date().getFullYear()} Hygienic</span><span>Carefully chosen. Clearly considered.</span></div></footer>;
}
