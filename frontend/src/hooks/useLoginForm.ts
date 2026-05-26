// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import { useState, useEffect, useRef } from "react";
import type { NavigateFunction, Location } from "react-router-dom";
import type { TFunction } from "i18next";
import { login } from "@/services/api";
import {
  parseLoginErrorDetails,
  performLogin,
  safeRedirectPath,
  normalizeLoginUsername,
  isLoginFormValid,
  type LoginErrorDetails,
} from "@/auth";
import { REMEMBER_USERNAME_KEY, REMEMBER_FLAG_KEY } from "@/auth/ragnarokLoginBrand";

type LoginLocationState = {
  from?: string;
};

export function useLoginForm(
  t: TFunction,
  navigate: NavigateFunction,
  location: Location,
  addToast: (message: string, type: "success" | "error" | "info") => void,
) {
  const passwordRef = useRef<HTMLInputElement>(null);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [remember, setRemember] = useState(false);
  const [loginError, setLoginError] = useState<LoginErrorDetails | null>(null);
  const [mfaCode, setMfaCode] = useState("");
  const [mfaStep, setMfaStep] = useState(false);
  const [loading, setLoading] = useState(false);

  const formValid = isLoginFormValid(username, password);

  useEffect(() => {
    try {
      const savedRemember = localStorage.getItem(REMEMBER_FLAG_KEY) === "1";
      const savedUsername = localStorage.getItem(REMEMBER_USERNAME_KEY);
      if (savedRemember && savedUsername) {
        setRemember(true);
        setUsername(savedUsername);
      }
    } catch {
      /* ignore storage errors */
    }
  }, []);

  useEffect(() => {
    if (loginError) {
      passwordRef.current?.focus();
    }
  }, [loginError]);

  const handleRememberChange = (checked: boolean) => {
    setRemember(checked);
    try {
      const trimmed = normalizeLoginUsername(username);
      if (checked && trimmed) {
        localStorage.setItem(REMEMBER_FLAG_KEY, "1");
        localStorage.setItem(REMEMBER_USERNAME_KEY, trimmed);
      } else {
        localStorage.removeItem(REMEMBER_FLAG_KEY);
        localStorage.removeItem(REMEMBER_USERNAME_KEY);
      }
    } catch {
      /* ignore */
    }
  };

  const handleUsernameChange = (value: string) => {
    setUsername(value);
    if (remember) {
      try {
        localStorage.setItem(REMEMBER_USERNAME_KEY, normalizeLoginUsername(value));
      } catch {
        /* ignore */
      }
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmedUsername = normalizeLoginUsername(username);
    if (!isLoginFormValid(trimmedUsername, password)) return;

    setLoading(true);
    setLoginError(null);
    try {
      const data = await login(trimmedUsername, password, mfaStep ? mfaCode : undefined);
      performLogin(data.token, data.refresh_token, data.user);
      addToast(t("login.welcomeUser", { name: data.user.username }), "success");
      try {
        if (remember) {
          localStorage.setItem(REMEMBER_FLAG_KEY, "1");
          localStorage.setItem(REMEMBER_USERNAME_KEY, trimmedUsername);
        } else {
          localStorage.removeItem(REMEMBER_FLAG_KEY);
          localStorage.removeItem(REMEMBER_USERNAME_KEY);
        }
      } catch {
        /* ignore */
      }
      const state = location.state as LoginLocationState | null;
      navigate(safeRedirectPath(state?.from, "/"), { replace: true });
    } catch (err) {
      const details = parseLoginErrorDetails(err, t);
      if (details.mfaRequired) {
        setMfaStep(true);
        setLoginError(null);
      } else {
        setLoginError(details);
      }
    } finally {
      setLoading(false);
    }
  };

  const clearError = () => setLoginError(null);

  return {
    username,
    password,
    showPassword,
    setShowPassword,
    remember,
    loginError,
    clearError,
    loading,
    formValid,
    passwordRef,
    handleRememberChange,
    handleUsernameChange,
    handleSubmit,
    setPassword,
    mfaCode,
    setMfaCode,
    mfaStep,
  };
}
