import type {Metadata} from "next";
import "./globals.css";
import {SiteHeader,SiteFooter} from "@/components/site-shell";
export const metadata:Metadata={
 title:{default:"Hygienic — everyday care, thoughtfully found",template:"%s · Hygienic"},
 description:"A considered marketplace for hygiene, personal care and trusted specialist support in Kampala.",
 applicationName:"Hygienic",
 metadataBase:new URL(process.env.NEXT_PUBLIC_SITE_URL||"http://localhost:3000"),
 openGraph:{title:"Hygienic — everyday care, thoughtfully found",description:"Everyday care, thoughtfully found in Kampala.",siteName:"Hygienic",type:"website"}
};
export default function RootLayout({children}:{children:React.ReactNode}){
 return <html lang="en"><body><a className="skip-link" href="#main-content">Skip to content</a><SiteHeader/><main id="main-content">{children}</main><SiteFooter/></body></html>;
}