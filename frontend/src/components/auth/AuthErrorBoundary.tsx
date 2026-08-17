// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { Component, type ReactNode } from "react";
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { AlertTriangle } from "lucide-react";

interface Props {
  children: ReactNode;
}

interface State {
  hasError: boolean;
  message: string;
}

// eslint-disable-next-line react-refresh/only-export-components -- class-based ErrorBoundary is inherent to React (no hook equivalent); react-refresh always flags it.
function AuthErrorFallback({
  message,
  onRetry,
  onReload,
}: {
  message: string;
  onRetry: () => void;
  onReload: () => void;
}) {
  const { t } = useTranslation();

  return (
    <div className="login-page login-accent-steel login-page-steel min-h-screen flex items-center justify-center px-6">
      <div className="login-glass login-glass-border rounded-2xl p-8 max-w-md w-full text-center shadow-2xl">
        <AlertTriangle className="h-10 w-10 text-amber-400 mx-auto mb-4" aria-hidden />
        <h1 className="text-lg font-bold text-white mb-2">{t("login.errorBoundary.title")}</h1>
        <p className="text-sm text-slate-400 mb-6 leading-relaxed">
          {message || t("login.errorBoundary.body")}
        </p>
        <div className="flex flex-col gap-2">
          <button type="button" onClick={onReload} className="login-btn-primary">
            {t("login.errorBoundary.reload")}
          </button>
          <button
            type="button"
            onClick={onRetry}
            className="login-btn-secondary w-full py-2.5"
          >
            {t("login.errorBoundary.tryAgain")}
          </button>
          <Link to="/login" className="login-btn-secondary block text-center py-2.5">
            {t("login.errorBoundary.backToSignIn")}
          </Link>
        </div>
      </div>
    </div>
  );
}

export default class AuthErrorBoundary extends Component<Props, State> {
  constructor(props: Props) {
    super(props);
    this.state = { hasError: false, message: "" };
  }

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, message: error.message };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    console.error("AuthErrorBoundary:", error, info.componentStack);
  }

  render() {
    if (!this.state.hasError) {
      return this.props.children;
    }

    return (
      <AuthErrorFallback
        message={this.state.message}
        onReload={() => window.location.reload()}
        onRetry={() => this.setState({ hasError: false, message: "" })}
      />
    );
  }
}
