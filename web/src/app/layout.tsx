import type {Metadata} from "next";
import {Inter} from "next/font/google";
import "./globals.css";
import "./photo-assets.css";
import {SiteHeader,SiteFooter} from "@/components/site-shell";
const inter=Inter({subsets:["latin"],display:"swap",variable:"--font-inter"});
export const metadata:Metadata={
 title:{default:"Hygienic — care for everyday life",template:"%s · Hygienic"},
 description:"Discover everyday hygiene and personal-care essentials, and connect with trusted specialists in Kampala.",
 applicationName:"Hygienic",
 metadataBase:new URL(process.env.NEXT_PUBLIC_SITE_URL||"http://localhost:3000"),
 openGraph:{title:"Hygienic — care for everyday life",description:"Everyday essentials and specialist support in Kampala.",siteName:"Hygienic",type:"website"}
};
export default function RootLayout({children}:{children:React.ReactNode}){
 return <html lang="en"><body className={`${inter.className} ${inter.variable}`}><a className="skip-link" href="#main-content">Skip to content</a><SiteHeader/><main id="main-content">{children}</main><SiteFooter/></body></html>;
}
