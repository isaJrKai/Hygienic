import type {Metadata} from "next";
import "../signin-refresh.css";
import {Suspense} from "react";
import {AuthForm} from "@/components/auth-form";

export const metadata:Metadata={title:"Sign in"};

export default function SignInPage(){
  return <div className="auth-page">
    <section className="auth-aside" role="img" aria-label="Blue laundry storefront-inspired artwork with bold WASH lettering and a front-loading washing machine">
      <span className="auth-aside-accessible">Clean clothes. Healthier you. Wash smart. Live better.</span>
    </section>
    <section className="auth-form-side" aria-label="Sign in to Hygienic">
      <Suspense fallback={<div className="auth-card">Preparing your sign-in…</div>}>
        <AuthForm/>
      </Suspense>
    </section>
  </div>;
}
