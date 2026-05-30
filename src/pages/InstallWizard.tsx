import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useLanguage } from "../App";

interface ManifestStage { id: string; label: string; description: string; optional: boolean; }
interface InstallProgress { stage: string; progress: number; status?: string; message: string; }
interface ProgressLog { stage: string; message: string; timestamp: number; }
interface Props { onComplete: () => void; }
type Step = "welcome" | "configure" | "installing" | "done";

function CheckItem({ label, ok }: { label: string; ok: boolean }) {
  const { t } = useLanguage();
  
  return (
    <div className="flex items-center gap-3 py-1.5">
      <div className={`w-6 h-6 rounded-full flex items-center justify-center flex-shrink-0 ${
        ok ? "bg-emerald-100 text-emerald-600" : "bg-slate-100 text-slate-400"
      }`}>
        {ok ? (
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round">
            <polyline points="20 6 9 17 4 12" />
          </svg>
        ) : (
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <line x1="18" y1="6" x2="6" y2="18" /><line x1="6" y1="6" x2="18" y2="18" />
          </svg>
        )}
      </div>
      <span className={`text-sm ${ok ? "text-slate-700" : "text-slate-500"}`}>{label}</span>
      {ok && <span className="text-xs text-emerald-500 ml-auto font-medium">{t.installWizard.configure.ready}</span>}
    </div>
  );
}

function StepIndicator({ current, total, label }: { current: number; total: number; label: string }) {
  return (
    <div className="flex items-center gap-3 mb-8">
      {Array.from({ length: total }).map((_, i) => (
        <div key={i} className="flex items-center gap-3">
          <div className={`w-8 h-8 rounded-full flex items-center justify-center text-sm font-semibold transition-all duration-300 ${
            i < current ? "bg-gradient-to-br from-emerald-500 to-emerald-600 text-white shadow-md shadow-emerald-500/20" :
            i === current ? "bg-gradient-to-br from-blue-500 to-indigo-600 text-white shadow-md shadow-blue-500/20" :
            "bg-slate-100 text-slate-400"
          }`}>{i + 1}</div>
          {i < total - 1 && <div className={`w-10 h-0.5 rounded-full ${i < current ? "bg-gradient-to-r from-emerald-500 to-emerald-400" : "bg-slate-200"}`} />}
        </div>
      ))}
      <span className="text-sm text-slate-500 ml-3 font-medium">{label}</span>
    </div>
  );
}

export default function InstallWizard({ onComplete }: Props) {
  const { t, lang } = useLanguage();
  
  const [step, setStep] = useState<Step>("welcome");
  const [stages, setStages] = useState<ManifestStage[]>([]);
  const [systemInfo, setSystemInfo] = useState<Record<string, any> | null>(null);
  const [installProgress, setInstallProgress] = useState<Record<string, InstallProgress>>({});
  const [currentStage, setCurrentStage] = useState<string>("");
  const [progressLogs, setProgressLogs] = useState<ProgressLog[]>([]);
  const [apiKey, setApiKey] = useState("");
  const [provider, setProvider] = useState("openrouter");

  useEffect(() => {
    invoke("get_installer_manifest").then((d: any) => setStages(d.stages || [])).catch(() => {});
  }, []);

  useEffect(() => {
    const u = listen<InstallProgress>("install-progress", (e) => {
      setInstallProgress((p) => ({ ...p, [e.payload.stage]: e.payload }));
      if (e.payload.status === "done" || e.payload.status === "error") setCurrentStage("");
      // Add to logs
      setProgressLogs((logs) => [...logs, {
        stage: e.payload.stage,
        message: e.payload.message,
        timestamp: Date.now(),
      }]);
    });
    return () => { u.then((fn) => fn()); };
  }, []);

  const hasHermes = systemInfo?.hermes_installed;

  async function handleDetect() {
    try {
      const info = await invoke<Record<string, any>>("detect_system");
      setSystemInfo(info);
      setStep("configure");
    } catch { /* ignore */ }
  }

  async function handleInstall() {
    setStep("installing");
    const todo = stages.filter((s) => !s.optional);
    for (const s of todo) {
      setCurrentStage(s.id);
      try { await invoke("run_install_stage", { stage: s.id }); } catch { /* ignore */ }
    }
    setStep("done");
  }

  const handleFinish = useCallback(() => {
    if (apiKey) {
      invoke("save_hermes_config", { configData: { model: { provider, default: "deepseek/deepseek-chat" } } }).catch(() => {});
    }
    onComplete();
  }, [apiKey, provider, onComplete]);

  // ── Welcome ──
  if (step === "welcome") {
    return (
      <div className="flex items-center justify-center h-screen bg-gradient-to-br from-slate-100 to-slate-200">
        <div className="text-center max-w-md animate-float">
          <div className="w-24 h-24 mx-auto mb-7 rounded-2xl bg-gradient-to-br from-blue-500 to-indigo-600 flex items-center justify-center shadow-xl shadow-blue-500/20">
            <span className="text-5xl font-bold text-white">M</span>
          </div>
          <h1 className="text-3xl font-bold mb-3 text-slate-800">{t.installWizard.welcome.title}</h1>
          <p className="text-slate-500 text-sm mb-6 leading-relaxed">
            {t.installWizard.welcome.subtitle}
          </p>

          {/* 提示信息 */}
          <div className="bg-amber-50 border border-amber-200 rounded-xl p-4 mb-6 text-left">
            <div className="flex items-start gap-3">
              <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="text-amber-600 flex-shrink-0 mt-0.5">
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="8" x2="12" y2="12" />
                <line x1="12" y1="16" x2="12.01" y2="16" />
              </svg>
              <div className="text-xs text-amber-800 space-y-1">
                <p><strong className="font-medium">{t.installWizard.welcome.instructions.title}</strong></p>
                {t.installWizard.welcome.instructions.lines.map((line, i) => (
                  <p key={i}>• {line}</p>
                ))}
              </div>
            </div>
          </div>

          <div className="space-y-3">
            <button
              onClick={handleDetect}
              className="w-64 py-3 bg-blue-500 hover:bg-blue-600 text-white rounded-xl text-sm font-semibold transition-all duration-200 shadow-lg shadow-blue-500/20 hover:shadow-blue-500/30 active:scale-[0.98]"
            >
              {t.installWizard.welcome.startBtn}
            </button>
            <div>
              <button
                onClick={onComplete}
                className="text-sm text-slate-500 hover:text-slate-700 transition-colors py-2"
              >
                {t.installWizard.welcome.alreadyInstalledBtn}
              </button>
            </div>
          </div>

          <div className="flex items-center justify-center gap-5 mt-10 text-xs text-slate-400">
            {t.installWizard.welcome.features.map((feature, i) => (
              <span key={i}>
                {feature}
                {i < t.installWizard.welcome.features.length - 1 && (
                  <>
                    <span className="w-1.5 h-1.5 rounded-full bg-slate-300 mx-5" />
                  </>
                )}
              </span>
            ))}
          </div>
        </div>
      </div>
    );
  }

  // ── Configure ──
  if (step === "configure") {
    return (
      <div className="flex items-center justify-center h-screen bg-gradient-to-br from-slate-100 to-slate-200">
        <div className="w-full max-w-md">
          <StepIndicator current={0} total={3} label={t.installWizard.configure.title} />

          {/* Detection Results */}
          <div className="glass rounded-2xl p-6 mb-5 shadow-lg">
            <h3 className="text-base font-semibold text-slate-800 mb-4 flex items-center gap-2">
              <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="text-blue-500">
                <rect x="2" y="3" width="20" height="14" rx="2" ry="2" />
                <line x1="8" y1="21" x2="16" y2="21" />
                <line x1="12" y1="17" x2="12" y2="21" />
              </svg>
              {t.installWizard.configure.systemEnv}
            </h3>
            <CheckItem label={t.installWizard.configure.checkItems.python} ok={systemInfo?.has_python} />
            <CheckItem label={t.installWizard.configure.checkItems.git} ok={systemInfo?.has_git} />
            <CheckItem label={t.installWizard.configure.checkItems.node} ok={systemInfo?.has_node} />
            <CheckItem label={t.installWizard.configure.checkItems.uv} ok={systemInfo?.has_uv} />

            <div className="h-px bg-slate-200 my-4" />

            <CheckItem label={t.installWizard.configure.checkItems.hermes} ok={hasHermes} />
            {hasHermes && systemInfo?.hermes_path && (
              <div className="ml-8 mt-2">
                <p className="text-xs text-slate-500 truncate font-mono bg-slate-100 px-2 py-1 rounded">{systemInfo.hermes_path}</p>
                {systemInfo.hermes_version && systemInfo.hermes_version !== "Not installed" && (
                  <p className={`text-xs mt-1.5 font-medium ${
                    systemInfo.hermes_version === "Repo extracted, needs setup" 
                      ? "text-amber-600" 
                      : "text-emerald-600"
                  }`}>
                    {systemInfo.hermes_version === "Repo extracted, needs setup" 
                      ? t.installWizard.configure.needsSetup 
                      : `${t.installWizard.configure.version} ${systemInfo.hermes_version}`}
                  </p>
                )}
              </div>
            )}
          </div>

          {/* Provider Selection */}
          <div className="glass rounded-2xl p-6 mb-5 shadow-lg">
            <h3 className="text-base font-semibold text-slate-800 mb-4 flex items-center gap-2">
              <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="text-blue-500">
                <circle cx="12" cy="12" r="3" />
                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
              </svg>
              {t.installWizard.configure.aiProvider}
            </h3>
            <select
              value={provider}
              onChange={(e) => setProvider(e.target.value)}
              className="w-full bg-white border border-slate-200 rounded-xl px-4 py-3 text-sm text-slate-700 outline-none focus:border-blue-400 focus:ring-2 focus:ring-blue-400/20 transition-all mb-4"
            >
              {Object.entries(t.config.providers).map(([key, value]) => (
                <option key={key} value={key}>{value}</option>
              ))}
            </select>
            <input
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder={t.installWizard.configure.apiKeyPlaceholder}
              className="w-full bg-white border border-slate-200 rounded-xl px-4 py-3 text-sm text-slate-700 placeholder-slate-400 outline-none focus:border-blue-400 focus:ring-2 focus:ring-blue-400/20 transition-all"
            />
          </div>

          <button
            onClick={hasHermes ? onComplete : handleInstall}
            className="w-full py-3 bg-blue-500 hover:bg-blue-600 text-white rounded-xl text-sm font-semibold transition-all duration-200 shadow-lg shadow-blue-500/20 active:scale-[0.98]"
          >
            {hasHermes ? t.installWizard.configure.continueBtn : t.installWizard.configure.installBtn}
          </button>
        </div>
      </div>
    );
  }

  // ── Installing ──
  if (step === "installing") {
    const todo = stages.filter((s) => !s.optional);
    const done = todo.filter((s) => installProgress[s.id]?.status === "done").length;
    const pct = todo.length > 0 ? Math.round((done / todo.length) * 100) : 0;
    const activeStage = currentStage ? stages.find((s) => s.id === currentStage) : null;
    const currentStageProgress = currentStage ? installProgress[currentStage] : null;

    return (
      <div className="flex items-center justify-center h-screen bg-gradient-to-br from-slate-100 to-slate-200 p-4">
        <div className="w-full max-w-lg">
          <StepIndicator current={1} total={3} label={t.installWizard.installing.title} />

          {/* Big progress circle */}
          <div className="flex justify-center mb-6">
            <div className="relative w-32 h-32">
              <svg className="w-full h-full -rotate-90" viewBox="0 0 120 120">
                <circle cx="60" cy="60" r="52" fill="none" stroke="rgba(148,163,184,0.2)" strokeWidth="7" />
                <circle cx="60" cy="60" r="52" fill="none" stroke="currentColor" strokeWidth="7"
                  strokeLinecap="round"
                  strokeDasharray={`${2 * Math.PI * 52}`}
                  strokeDashoffset={`${2 * Math.PI * 52 * (1 - pct / 100)}`}
                  className="text-blue-500 transition-all duration-700 ease-out"
                />
              </svg>
              <div className="absolute inset-0 flex items-center justify-center">
                <span className="text-3xl font-bold text-slate-800">{pct}%</span>
              </div>
            </div>
          </div>

          {/* Current Stage Info */}
          {activeStage && (
            <div className="glass rounded-2xl p-4 mb-4 shadow-lg">
              <div className="flex items-center gap-3 mb-2">
                <div className="w-2 h-2 rounded-full bg-blue-500 animate-pulse" />
                <span className="text-sm font-medium text-slate-700">{activeStage.label}</span>
                {currentStageProgress?.progress !== undefined && (
                  <span className="ml-auto text-xs text-blue-600">{currentStageProgress.progress}%</span>
                )}
              </div>
              {currentStageProgress?.message && (
                <p className="text-xs text-slate-500 pl-5">{currentStageProgress.message}</p>
              )}
            </div>
          )}

          {/* Stage list */}
          <div className="glass rounded-2xl p-4 space-y-1.5 max-h-32 overflow-y-auto shadow-lg mb-4">
            {todo.map((s) => {
              const p = installProgress[s.id];
              const active = currentStage === s.id;
              const done = p?.status === "done";
              const err = p?.status === "error";
              return (
                <div key={s.id} className={`flex items-center gap-3 px-3 py-2 rounded-xl text-sm transition-all ${
                  active ? "bg-blue-50" : done ? "" : "opacity-50"
                }`}>
                  <span className={`w-5 h-5 rounded-full flex items-center justify-center flex-shrink-0 ${
                    done ? "bg-emerald-100 text-emerald-600" :
                    err ? "bg-red-100 text-red-600" :
                    active ? "bg-blue-100 text-blue-600" :
                    "bg-slate-100 text-slate-400"
                  }`}>
                    {done ? "✓" : err ? "!" : active ? "●" : "○"}
                  </span>
                  <span className={done ? "text-slate-700" : "text-slate-500"}>{s.label}</span>
                  {active && <span className="ml-auto text-xs text-blue-600 animate-pulse font-medium">{t.installWizard.installing.inProgress}</span>}
                </div>
              );
            })}
          </div>

          {/* Progress Log */}
          <div className="glass rounded-2xl p-4 shadow-lg">
            <h4 className="text-xs font-medium text-slate-600 mb-2 flex items-center gap-2">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" />
                <polyline points="14 2 14 8 20 8" />
                <line x1="16" y1="13" x2="8" y2="13" />
                <line x1="16" y1="17" x2="8" y2="17" />
                <polyline points="10 9 9 9 8 9" />
              </svg>
              {t.installWizard.installing.logTitle}
            </h4>
            <div className="h-32 overflow-y-auto space-y-1 font-mono text-xs">
              {progressLogs.length === 0 ? (
                <p className="text-slate-400 italic">{t.installWizard.installing.logEmpty}</p>
              ) : (
                progressLogs.map((log, i) => (
                  <div key={i} className="flex gap-2">
                    <span className="text-slate-400 flex-shrink-0">[{log.stage}]</span>
                    <span className="text-slate-600">{log.message}</span>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      </div>
    );
  }

  // ── Done ──
  return (
    <div className="flex items-center justify-center h-screen bg-gradient-to-br from-slate-100 to-slate-200">
      <div className="text-center max-w-sm animate-scale-in">
        <div className="w-24 h-24 mx-auto mb-7 rounded-full bg-emerald-100 flex items-center justify-center">
          <svg className="w-11 h-11 text-emerald-600" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
            <polyline points="20 6 9 17 4 12" />
          </svg>
        </div>
        <h2 className="text-2xl font-bold mb-3 text-slate-800">{t.installWizard.done.title}</h2>
        <p className="text-slate-500 text-sm mb-9">{t.installWizard.done.subtitle}</p>
        <button
          onClick={handleFinish}
          className="px-10 py-3 bg-blue-500 hover:bg-blue-600 text-white rounded-xl text-sm font-semibold transition-all duration-200 shadow-lg shadow-blue-500/20 active:scale-[0.98]"
        >
          {t.installWizard.done.startBtn}
        </button>
      </div>
    </div>
  );
}
