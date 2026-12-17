import type {Metadata} from "next";
import Link from "next/link";
import {Suspense} from "react";
import {AuthForm} from "@/components/auth-form";
import {ButtonLink} from "@/components/ui/button";
import {ArrowUpRight} from "lucide-react";
import {WasherMark} from "@/components/washer-mark";
export const metadata:Metadata={title:"Sign in"};
export default function SignInPage(){return <div className="auth-page"><div className="auth-aside"><span className="auth-aside-mark"><WasherMark/></span><p className="eyebrow">HYGIENIC, YOUR WAY</p><h2>Everyday care,<br/><em>all in one place.</em></h2><p>Keep your orders, saved care and conversations together.</p><ButtonLink href="/discover" variant="quiet" size="sm" endIcon={<ArrowUpRight size={15}/>}>Continue browsing</ButtonLink></div><div className="auth-form-side"><Suspense fallback={<div className="auth-card">Preparing your sign-in…</div>}><AuthForm/></Suspense></div></div>;}