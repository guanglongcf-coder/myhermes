import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLanguage } from "../App";

export default function LogViewer() {
  const { t, lang } = useLanguage();
  
  const [lines, setLines] = useState<string[]>([]);
  const [tail, setTail] = useState(true);
  const scrollRef = useRef<HTMLDivElement>(null);
  const autoScroll = useRef(true);

  useEffect(() => {
    fetchLogs();
    const interval = setInterval(fetchLogs, 4000);
    return () => clearInterval(interval);
  }, []);

  useEffect(() => {
    if (autoScroll.current && scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [lines]);

  async function fetchLogs() {
    try {
      const data = await invoke<string>("get_logs", { sinceMinutes: 60 });
      setLines(data.split("\n").filter(Boolean));
    } catch { /* ignore */ }
  }

  function levelColor(line: string) {
    if (line.includes("ERROR") || /error/i.test(line)) return "text-red-500";
    if (line.includes("WARN") || /warn(ing)?/i.test(line)) return "text-yellow-600";
    if (line.includes("INFO") || /info/i.test(line)) return "text-blue-600";
    if (line.includes("SUCCESS") || /success/i.test(line)) return "text-emerald-600";
    if (line.includes("DEBUG") || /debug/i.test(line)) return "text-slate-500";
    return "text-slate-600";
  }

  return (
    <div className="flex flex-col h-full pt-16">
      {/* Toolbar */}
      <div className="flex items-center justify-between px-5 py-3 bg-slate-200/60 border-b border-slate-300/60 shrink-0 shadow-sm backdrop-blur-sm">
        <div className="flex items-center gap-3">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-blue-500">
            <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" /><polyline points="14 2 14 8 20 8" />
          </svg>
          <span className="text-sm font-semibold text-slate-700">{t.logs.title}</span>
          <span className="text-xs text-slate-500 bg-slate-100 px-2 py-0.5 rounded-full">{lines.length} {lang === 'zh' ? "行" : "lines"}</span>
        </div>
        <div className="flex gap-2">
          <button onClick={() => setTail(!tail)}
            className={`px-3 py-1.5 text-xs rounded-xl transition-all duration-200 ${
              tail ? "bg-blue-100 text-blue-600" : "bg-slate-200 text-slate-500 hover:text-slate-700"
            }`}>
            {lang === 'zh' ? "实时" : "Live"}
          </button>
          <button onClick={fetchLogs}
            className="px-3 py-1.5 text-xs bg-slate-200 hover:bg-slate-300 text-slate-600 rounded-xl transition-all duration-200">
            {lang === 'zh' ? "刷新" : "Refresh"}
          </button>
        </div>
      </div>

      {/* Content */}
      <div ref={scrollRef} onScroll={() => {
        if (!scrollRef.current) return;
        const el = scrollRef.current;
        autoScroll.current = el.scrollHeight - el.scrollTop - el.clientHeight < 50;
      }} className="flex-1 overflow-y-auto p-6 font-mono text-[11px] leading-relaxed bg-slate-100">
        {lines.length === 0 ? (
          <div className="flex items-center justify-center h-full">
            <div className="text-center">
              <svg className="mx-auto mb-3 opacity-30" width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                <polyline points="14 2 14 8 20 8" />
              </svg>
              <p className="text-slate-400 text-xs italic">
                {lang === 'zh' ? "启动 Gateway 后将显示日志" : "Logs will appear after Gateway starts"}
              </p>
            </div>
          </div>
        ) : (
          <div className="space-y-0.5">
            {lines.map((line, i) => (
              <div key={i} className={`${levelColor(line)} hover:bg-white/70 rounded-lg px-2 py-1 transition-colors`}>
                <span className="text-slate-400 mr-3 select-none w-10 inline-block text-right font-medium">{i + 1}</span>
                <span>{line}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
