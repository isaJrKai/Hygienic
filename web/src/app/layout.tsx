import type {Metadata} from "next";
import {Inter} from "next/font/google";
import "./globals.css";
import "./photo-assets.css";
import {SiteHeader,SiteFooter} from "@/components/site-shell";
const inter=Inter({subsets:["latin"],display:"swap",variable:"--font-inter"});
const siteUrl=process.env.NEXT_PUBLIC_SITE_URL||"https://hygienic-web.vercel.app";
export const metadata:Metadata={
 title:{default:"Hygienic — everyday care, thoughtfully found",template:"%s · Hygienic"},
 description:"A considered marketplace for hygiene, personal care and trusted specialist support in Kampala.",
 applicationName:"Hygienic",
 metadataBase:new URL(siteUrl),
 openGraph:{title:"Hygienic — everyday care, thoughtfully found",description:"Everyday care, thoughtfully found in Kampala.",siteName:"Hygienic",type:"website"}
};
export default function RootLayout({children}:{children:React.ReactNode}){
 return <html lang="en"><body className={`${inter.className} ${inter.variable}`}><a className="skip-link" href="#main-content">Skip to content</a><SiteHeader/><main id="main-content">{children}</main><SiteFooter/></body></html>;
}
