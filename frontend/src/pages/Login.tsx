import { useState, useEffect } from "react";
import { useNavigate, useLocation } from "react-router-dom";
import { Server, Lock, UserIcon } from "lucide-react";
import { login, getAuthConfig } from "@/services/api";
import { useAuthStore } from "@/stores/auth";
import ErrorAlert from "@/components/ui/ErrorAlert";

export default function Login() {
  const navigate = useNavigate();
  const location = useLocation();
  const authLogin = useAuthStore((s) => s.login);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [oidcAuthorizeUrl, setOidcAuthorizeUrl] = useState<string | null>(null);

  useEffect(() => {
    getAuthConfig()
      .then((c) => {
        if (c.oidc_enabled && c.oidc_authorize_url) {
          setOidcAuthorizeUrl(c.oidc_authorize_url);
        }
      })
      .catch(() => {});
  }, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!username || !password) return;

    setLoading(true);
    setError(null);
    try {
      const data = await login(username, password);
      authLogin(data.token, data.refresh_token, data.user);
      const state = location.state as unknown;
      const rawFrom =
        state != null &&
        typeof state === "object" &&
        "from" in state &&
        typeof (state as { from: unknown }).from === "string"
          ? (state as { from: string }).from
          : "/";
      // Prevent open redirect - ensure path is relative and same-origin
      const safePath = rawFrom.startsWith('/') && !rawFrom.startsWith('//') ? rawFrom : '/';
      navigate(safePath, { replace: true });
    } catch {
      setError("Invalid username or password");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen bg-surface-300 flex items-center justify-center p-4 relative overflow-hidden">
      {/* Background gradient effects */}
      <div className="absolute top-0 left-1/4 w-96 h-96 bg-primary-500/5 rounded-full blur-3xl pointer-events-none" />
      <div className="absolute bottom-0 right-1/4 w-96 h-96 bg-info/5 rounded-full blur-3xl pointer-events-none" />
      <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[600px] h-[600px] bg-primary-900/10 rounded-full blur-3xl pointer-events-none" />

      <div className="w-full max-w-sm relative z-10 animate-fade-in">
        {/* Logo */}
        <div className="flex flex-col items-center mb-8">
          <div className="w-16 h-16 rounded-2xl bg-gradient-to-br from-primary-400 to-primary-700 flex items-center justify-center mb-4 shadow-2xl shadow-primary-500/30 ring-1 ring-primary-400/20">
            <Server className="h-8 w-8 text-white" />
          </div>
          <h1 className="text-2xl font-bold text-gradient tracking-tight">Ragnarok</h1>
          <p className="text-sm text-slate-500 mt-1">Enterprise VM Management</p>
        </div>

        {/* Card */}
        <div className="glass-card rounded-xl p-6">
          {error && <ErrorAlert message={error} className="mb-4 p-3 text-sm text-center" />}

          <form onSubmit={handleSubmit} className="space-y-4">
            <div>
              <label
                htmlFor="username"
                className="block text-xs font-medium text-primary-400/80 mb-1.5 uppercase tracking-wider"
              >
                Username
              </label>
              <div className="relative">
                <UserIcon className="absolute left-3 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-slate-500" />
                <input
                  id="username"
                  type="text"
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  className="w-full pl-9 pr-3 py-2.5 bg-surface-200 border border-primary-700/20 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all"
                  placeholder="admin"
                  autoComplete="username"
                  required
                />
              </div>
            </div>

            <div>
              <label
                htmlFor="password"
                className="block text-xs font-medium text-primary-400/80 mb-1.5 uppercase tracking-wider"
              >
                Password
              </label>
              <div className="relative">
                <Lock className="absolute left-3 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-slate-500" />
                <input
                  id="password"
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  className="w-full pl-9 pr-3 py-2.5 bg-surface-200 border border-primary-700/20 rounded-lg text-white text-sm focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all"
                  placeholder="Enter password"
                  autoComplete="current-password"
                  required
                />
              </div>
            </div>

            <button
              type="submit"
              disabled={loading}
              className="w-full py-2.5 bg-gradient-to-r from-primary-500 to-primary-600 text-white rounded-lg hover:from-primary-400 hover:to-primary-500 disabled:opacity-50 transition-all font-medium text-sm shadow-lg shadow-primary-500/20 hover:shadow-primary-500/30"
            >
              {loading ? (
                <span className="flex items-center justify-center gap-2">
                  <svg className="animate-spin h-4 w-4" viewBox="0 0 24 24">
                    <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
                    <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
                  </svg>
                  Signing in...
                </span>
              ) : "Sign In"}
            </button>

            {oidcAuthorizeUrl && (
              <>
                <div className="relative my-4">
                  <div className="absolute inset-0 flex items-center">
                    <div className="w-full border-t border-primary-700/30" />
                  </div>
                  <div className="relative flex justify-center text-[10px] uppercase tracking-wider">
                    <span className="px-2 bg-surface-200 text-slate-500">or</span>
                  </div>
                </div>
                <a
                  href={oidcAuthorizeUrl}
                  className="block w-full py-2.5 text-center rounded-lg border border-primary-600/40 text-primary-300 text-sm hover:bg-primary-500/10 transition-colors"
                >
                  Continue with OIDC / SSO
                </a>
                <p className="text-[10px] text-slate-600 text-center mt-2">
                  Redirect URI should be <code className="text-slate-500">{window.location.origin}/auth/callback</code>
                </p>
              </>
            )}
          </form>
        </div>

        <p className="text-[10px] text-slate-600 text-center mt-6 font-mono uppercase tracking-widest">
          Coral-Terracotta Theme
        </p>
      </div>
    </div>
  );
}
