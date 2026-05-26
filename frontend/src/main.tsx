// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter } from "react-router-dom";
import App from "./App.tsx";
import AuthSessionSync from "./components/auth/AuthSessionSync.tsx";
import ErrorBoundary from "./components/ErrorBoundary.tsx";
import ToastContainer from "./components/ToastContainer.tsx";
import "./i18n";
import "./index.css";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ErrorBoundary>
      <BrowserRouter>
        <AuthSessionSync />
        <App />
        <ToastContainer />
      </BrowserRouter>
    </ErrorBoundary>
  </React.StrictMode>,
);
