import { useEffect } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { exchangeOidcCode } from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import { useToastStore } from "@/stores/toast";

export default function OidcCallback() {
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const login = useAuthStore((s) => s.login);
  const addToast = useToastStore((s) => s.addToast);

  useEffect(() => {
    const code = params.get("code");
    if (!code) {
      addToast("OIDC callback missing code", "error");
      navigate("/login");
      return;
    }
    void (async () => {
      try {
        const res = await exchangeOidcCode(code);
        login(res.token, res.refresh_token, res.user as Parameters<typeof login>[2]);
        addToast("Signed in with OIDC", "success");
        navigate("/");
      } catch {
        addToast("OIDC sign-in failed", "error");
        navigate("/login");
      }
    })();
  }, [params, navigate, login, addToast]);

  return (
    <div className="min-h-screen flex items-center justify-center bg-surface-50">
      <p className="text-slate-400">Completing sign-in…</p>
    </div>
  );
}
