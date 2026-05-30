import { useState, useEffect, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLanguage } from "../App";

interface Section { key: string; labelKey: string; icon: JSX.Element; fields: { key: string; labelKey: string; type: string; options?: string[]; placeholder?: string }[] }

export default function ConfigPage() {
  const { t, lang } = useLanguage();
  
  const [config, setConfig] = useState<Record<string, any>>({});
  const [saving, setSaving] = useState(false);
  const [msg, setMsg] = useState("");
  const [activeTab, setActiveTab] = useState("model");

  useEffect(() => { loadConfig(); }, []);

  async function loadConfig() {
    try {
      const data = await invoke<Record<string, any>>("get_hermes_config");
      setConfig(data);
    } catch { /* ignore */ }
  }

  async function handleSave() {
    setSaving(true);
    try {
      await invoke("save_hermes_config", { configData: config });
      setMsg(t.config.configSaved);
      setTimeout(() => setMsg(""), 2000);
    } catch (e) {
      setMsg(`${t.common.error}: ${e}`);
    }
    setSaving(false);
  }

  function update(section: string, field: string, value: any) {
    setConfig((prev) => ({ ...prev, [section]: { ...(prev[section] || {}), [field]: value } }));
  }

  const sections: Section[] = useMemo(() => [{
    key: "model", labelKey: "model",
    icon: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" /></svg>,
    fields: [
      { key: "provider", labelKey: "provider", type: "select", options: ["openrouter", "anthropic", "openai", "deepseek", "google", "local"] },
      { key: "default", labelKey: "default", type: "text", placeholder: "deepseek/deepseek-chat" },
      { key: "base_url", labelKey: "baseUrl", type: "text", placeholder: "https://openrouter.ai/api/v1" },
      { key: "api_key", labelKey: "apiKey", type: "password", placeholder: "sk-..." },
    ],
  }, {
    key: "agent", labelKey: "agent",
    icon: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 2L2 7l10 5 10-5-10-5z" /><path d="M2 17l10 5 10-5" /><path d="M2 12l10 5 10-5" /></svg>,
    fields: [
      { key: "max_turns", labelKey: "maxTurns", type: "number", placeholder: "90" },
    ],
  }, {
    key: "display", labelKey: "display",
    icon: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2" /><line x1="8" y1="21" x2="16" y2="21" /><line x1="12" y1="17" x2="12" y2="21" /></svg>,
    fields: [
      { key: "skin", labelKey: "skin", type: "text", placeholder: "default" },
      { key: "tool_progress", labelKey: "toolProgress", type: "select", options: ["true", "false"] },
    ],
  }, {
    key: "terminal", labelKey: "terminal",
    icon: <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><polyline points="4 17 10 11 4 5" /><line x1="12" y1="19" x2="20" y2="19" /></svg>,
    fields: [
      { key: "backend", labelKey: "backend", type: "select", options: ["local", "docker", "ssh"] },
      { key: "timeout", labelKey: "timeout", type: "number", placeholder: "180" },
    ],
  }], [t]);

  const curSection = sections.find((s) => s.key === activeTab)!;

  const fieldLabels: Record<string, Record<string, string>> = {
    zh: {
      provider: "提供商",
      default: "默认模型",
      baseUrl: "Base URL",
      apiKey: "API Key",
      maxTurns: "最大轮次",
      skin: "皮肤",
      toolProgress: "工具进度显示",
      backend: "后端",
      timeout: "超时（秒）",
    },
    en: {
      provider: "Provider",
      default: "Default Model",
      baseUrl: "Base URL",
      apiKey: "API Key",
      maxTurns: "Max Turns",
      skin: "Skin",
      toolProgress: "Tool Progress",
      backend: "Backend",
      timeout: "Timeout (s)",
    },
  };

  const getFieldLabel = (key: string) => {
    return fieldLabels[lang]?.[key] || key;
  };

  return (
    <div className="flex h-full pt-16">
      {/* Left sidebar */}
      <div className="w-52 bg-slate-200/60 border-r border-slate-300/60 px-4 pb-4 space-y-1 shrink-0 shadow-sm backdrop-blur-sm">
        <h2 className="text-[10px] font-semibold text-slate-500 uppercase tracking-wider px-2 pb-3 pt-1">{t.config.title}</h2>
        {sections.map((s) => (
          <button key={s.key} onClick={() => setActiveTab(s.key)}
            className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-xl text-sm transition-all duration-200 ${
              activeTab === s.key
                ? "bg-white text-blue-600 shadow-sm shadow-blue-500/10"
                : "text-slate-500 hover:text-slate-700 hover:bg-white/80"
            }`}>
            {s.icon}
            {s.labelKey === "model" ? t.config.model : s.labelKey === "agent" ? t.config.agent : s.labelKey === "display" ? t.config.display : s.labelKey}
          </button>
        ))}
      </div>

      {/* Config form */}
      <div className="flex-1 p-8 overflow-y-auto">
        <div className="max-w-md" key={activeTab}>
          <div className="flex items-center gap-3 mb-7">
            <div className="p-3 bg-blue-100 rounded-xl text-blue-600">
              {curSection.icon}
            </div>
            <h3 className="text-xl font-bold text-slate-800">
              {curSection.labelKey === "model" ? t.config.model : curSection.labelKey === "agent" ? t.config.agent : curSection.labelKey === "display" ? t.config.display : curSection.labelKey}
            </h3>
          </div>
          <div className="space-y-5">
            {curSection.fields.map((f) => (
              <div key={f.key} className="glass rounded-xl p-4 shadow-sm">
                <label className="block text-sm text-slate-600 mb-2 font-medium">{getFieldLabel(f.key)}</label>
                {f.type === "select" ? (
                  <select value={config[curSection.key]?.[f.key] ?? ""} onChange={(e) => update(curSection.key, f.key, e.target.value)}
                    className="w-full bg-white border border-slate-200 rounded-xl px-4 py-3 text-sm text-slate-700 outline-none focus:border-blue-400 focus:ring-2 focus:ring-blue-400/20 transition-all">
                    {(f.options || []).map((o) => {
                      const providerLabel = t.config.providers?.[o as keyof typeof t.config.providers];
                      return <option key={o} value={o}>{providerLabel || o}</option>;
                    })}
                  </select>
                ) : (
                  <input type={f.type} value={config[curSection.key]?.[f.key] ?? ""}
                    onChange={(e) => update(curSection.key, f.key, e.target.value)}
                    placeholder={f.placeholder}
                    className="w-full bg-white border border-slate-200 rounded-xl px-4 py-3 text-sm text-slate-700 placeholder-slate-400 outline-none focus:border-blue-400 focus:ring-2 focus:ring-blue-400/20 transition-all" />
                )}
              </div>
            ))}
          </div>

          <div className="mt-8 flex items-center gap-4">
            <button onClick={handleSave} disabled={saving}
              className="px-6 py-2.5 bg-blue-100 hover:bg-blue-200 disabled:opacity-50 text-blue-700 rounded-xl text-sm font-semibold transition-all active:scale-[0.98]">
              {saving ? t.common.loading : t.config.saveConfig}
            </button>
            {msg && <span className="text-sm text-slate-500">{msg}</span>}
          </div>
        </div>
      </div>
    </div>
  );
}
