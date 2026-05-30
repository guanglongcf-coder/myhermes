import { useState, useEffect, createContext, useContext, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import Sidebar from "./components/Sidebar";
import InstallWizard from "./pages/InstallWizard";
import Dashboard from "./pages/Dashboard";
import ConfigPage from "./pages/ConfigPage";
import LogViewer from "./pages/LogViewer";
import ChatPage from "./pages/ChatPage";
import { Language, Translations, translations, getStoredLanguage, setStoredLanguage, detectSystemLanguage } from "./i18n";

export type Page = "dashboard" | "chat" | "config" | "logs";

interface LanguageContextType {
  lang: Language;
  t: Translations;
  setLang: (lang: Language) => void;
  detectSystemLanguage: () => Language;
}

const LanguageContext = createContext<LanguageContextType | undefined>(undefined);

export function useLanguage() {
  const context = useContext(LanguageContext);
  if (!context) {
    throw new Error("useLanguage must be used within a LanguageProvider");
  }
  return context;
}

function App() {
  const [page, setPage] = useState<Page>("dashboard");
  const [installState, setInstallState] = useState<"loading" | "installed" | "not-installed">("loading");
  const [hermesInfo, setHermesInfo] = useState<{ path?: string; version?: string }>({});
  const [lang, setLang] = useState<Language>(getStoredLanguage());

  const handleSetLang = useCallback((newLang: Language) => {
    setLang(newLang);
    setStoredLanguage(newLang);
  }, []);

  const contextValue: LanguageContextType = {
    lang,
    t: translations[lang],
    setLang: handleSetLang,
    detectSystemLanguage,
  };

  useEffect(() => {
    let cancelled = false;
    let retries = 0;

    async function detect() {
      while (retries < 5) {
        try {
          const info = await invoke<{
            hermes_installed: boolean;
            hermes_path?: string;
            hermes_version?: string;
          }>("detect_system");

          if (cancelled) return;

          if (info.hermes_installed) {
            setHermesInfo({
              path: info.hermes_path,
              version: info.hermes_version,
            });
            setInstallState("installed");
            return;
          }

          // Also try get_hermes_status as fallback
          const status = await invoke<{ installed: boolean }>("get_hermes_status");
          if (status.installed) {
            setInstallState("installed");
            return;
          }
        } catch {
          // Backend not ready yet, retry
        }

        retries++;
        if (retries < 5) {
          await new Promise((r) => setTimeout(r, 800));
        }
      }

      if (!cancelled) {
        setInstallState("not-installed");
      }
    }

    detect();
    return () => { cancelled = true; };
  }, []);

  const loadingText = lang === 'zh' ? '正在扫描系统...' : 'Scanning system...';

  if (installState === "loading") {
    return (
      <div className="flex items-center justify-center h-screen bg-gradient-to-br from-slate-100 to-slate-200">
        <div className="text-center animate-float">
          <div className="w-20 h-20 mx-auto mb-6 rounded-2xl bg-gradient-to-br from-blue-500 to-indigo-600 flex items-center justify-center shadow-xl shadow-blue-500/20">
            <span className="text-4xl font-bold text-white">M</span>
          </div>
          <div className="flex items-center justify-center gap-2 text-slate-500 text-sm">
            <div className="w-2.5 h-2.5 rounded-full bg-blue-500 animate-pulse" />
            {loadingText}
          </div>
        </div>
      </div>
    );
  }

  if (installState === "not-installed") {
    return (
      <LanguageContext.Provider value={contextValue}>
        <InstallWizard
          onComplete={() => setInstallState("installed")}
        />
      </LanguageContext.Provider>
    );
  }

  return (
    <LanguageContext.Provider value={contextValue}>
      <div className="flex h-screen bg-gradient-to-br from-slate-100 to-slate-200 text-slate-700">
        <Sidebar currentPage={page} onNavigate={setPage} />
        <main className="flex-1 overflow-hidden relative">
          {/* Grid background */}
          <div className="absolute inset-0 bg-grid pointer-events-none" />

          {/* Language switcher - 更高的z-index确保在最上层 */}
          <div className="absolute top-4 right-4 z-50 flex gap-2 bg-white/90 p-1.5 rounded-xl shadow-sm border border-slate-200">
            {(['zh', 'en'] as Language[]).map((l) => (
              <button
                key={l}
                onClick={() => handleSetLang(l)}
                className={`px-3 py-1.5 rounded-lg text-sm font-medium transition-all ${
                  lang === l
                    ? 'bg-blue-500 text-white shadow-md'
                    : 'text-slate-600 hover:bg-slate-100'
                }`}
              >
                {translations[l].language[l]}
              </button>
            ))}
          </div>

          {/* 内容区域 - 不添加额外padding，让页面自己处理，避免双重padding */}
          <div className="relative h-full z-10">
            {page === "dashboard" && (
              <Dashboard 
                hermesPath={hermesInfo.path} 
                hermesVersion={hermesInfo.version}
                onNavigate={(p) => setPage(p as Page)}
              />
            )}
            {page === "chat" && <ChatPage />}
            {page === "config" && <ConfigPage />}
            {page === "logs" && <LogViewer />}
          </div>
        </main>
      </div>
    </LanguageContext.Provider>
  );
}

export default App;
