import { useState, useEffect, useCallback, useMemo, memo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useLanguage } from "../App";

interface HermesStatus {
  installed: boolean;
  hermes_path: string | null;
  pty_running: boolean;
  gateway_running: boolean;
  version: string;
}

interface InstallationStatus {
  has_repo: boolean;
  has_source: boolean;
  has_venv: boolean;
  has_python: boolean;
  needs_setup: boolean;
  repo_dir: string;
}

interface Props {
  hermesPath?: string;
  hermesVersion?: string;
  onNavigate?: (page: string) => void;
}

const StatusDot = memo(({ active }: { active: boolean; pulse?: boolean }) => {
  return (
    <span className={`w-2.5 h-2.5 rounded-full block ${
      active ? "bg-emerald-500" : "bg-slate-300"
    }`} />
  );
});

const StatCard = memo(({ title, value, sub, active, onClick, icon }: {
  title: string;
  value: string;
  sub?: string;
  active?: boolean;
  onClick?: () => void;
  icon: JSX.Element;
}) => {
  return (
    <button
      onClick={onClick}
      disabled={!onClick}
      className={`glass rounded-2xl p-5 text-left transition-all duration-300 hover:bg-blue-50/80 hover:border-blue-200 ${
        onClick ? "cursor-pointer" : "cursor-default"
      }`}
    >
      <div className="flex items-start justify-between mb-4">
        <div className={`p-3 rounded-xl ${
          active ? "bg-blue-100 text-blue-600" : "bg-slate-100 text-slate-400"
        }`}>
          {icon}
        </div>
        <StatusDot active={!!active} />
      </div>
      <p className="text-sm text-slate-500 mb-1.5 font-medium">{title}</p>
      <p className={`text-xl font-bold ${
        active ? "text-slate-800" : "text-slate-400"
      }`}>{value}</p>
      {sub && (
        <p className="text-xs text-slate-400 mt-2 truncate">{sub}</p>
      )}
    </button>
  );
});

const ActionCard = memo(({ title, desc, icon, onClick, disabled, active }: {
  title: string;
  desc: string;
  icon: JSX.Element;
  onClick?: () => void;
  disabled?: boolean;
  active?: boolean;
}) => {
  return (
    <button
      onClick={onClick}
      disabled={disabled || !onClick}
      className={`glass rounded-xl p-4 flex items-center gap-4 text-left transition-all duration-300 w-full ${
        disabled || !onClick
          ? "cursor-not-allowed opacity-70"
          : "hover:bg-blue-50/80 hover:border-blue-200 cursor-pointer"
      }`}
    >
      <div className={`p-3 rounded-xl flex-shrink-0 ${
        active 
          ? "bg-emerald-100 text-emerald-600" 
          : disabled 
            ? "bg-slate-100 text-slate-400"
            : "bg-blue-100 text-blue-600"
      }`}>
        {icon}
      </div>
      <div className="min-w-0">
        <p className={`text-sm font-semibold ${
          active ? "text-emerald-700" : disabled ? "text-slate-500" : "text-slate-700"
        }`}>
          {title}
        </p>
        <p className="text-xs text-slate-500 truncate">{desc}</p>
      </div>
      {active && (
        <span className="ml-auto flex items-center gap-1 text-xs text-emerald-600">
          <span className="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse" />
          运行中
        </span>
      )}
    </button>
  );
});

const ActivityItem = memo(({ time, text, type }: { time: string; text: string; type: "info" | "success" | "error" }) => {
  const colors = {
    info: "text-blue-500",
    success: "text-emerald-500",
    error: "text-red-500",
  };
  return (
    <div className="flex items-start gap-3 text-sm py-2">
      <span className="text-[10px] font-mono text-slate-400 mt-0.5 w-14 flex-shrink-0">{time}</span>
      <span className={`w-1.5 h-1.5 rounded-full mt-2 flex-shrink-0 ${colors[type]}`} />
      <span className="text-slate-600">{text}</span>
    </div>
  );
});

export default function Dashboard({ hermesPath, hermesVersion, onNavigate }: Props) {
  const { t, lang } = useLanguage();
  
  const [status, setStatus] = useState<HermesStatus | null>(null);
  const [installStatus, setInstallStatus] = useState<InstallationStatus | null>(null);
  const [isInstalling, setIsInstalling] = useState(false);
  const [installProgress, setInstallProgress] = useState<{ stage: string; progress: number; message: string; status: string } | null>(null);
  const [lastFetchTime, setLastFetchTime] = useState(0);

  const handleNavigate = useCallback((page: string) => {
    onNavigate?.(page);
  }, [onNavigate]);

  // 轮询状态，每5秒检查一次以减少性能开销
  useEffect(() => {
    fetchStatus();
    fetchInstallStatus();
    const interval = setInterval(() => {
      fetchStatus();
      fetchInstallStatus();
    }, 5000); // 改为 5 秒

    // 监听安装进度事件
    let unlistenInstall: (() => void) | null = null;
    listen("install_progress", (event: any) => {
      const payload = event.payload as any;
      setInstallProgress({
        stage: payload.stage || "",
        progress: payload.progress || 0,
        message: payload.message || "",
        status: "running"
      });
    }).then((unlisten: any) => {
      unlistenInstall = unlisten;
    });

    return () => {
      clearInterval(interval);
      unlistenInstall?.();
    };
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const fetchStatus = useCallback(async () => {
    const now = Date.now();
    // 快速响应：如果距离上次请求不到0.5秒，跳过
    if (now - lastFetchTime < 500) return;
    setLastFetchTime(now);

    try {
      const data = await invoke<HermesStatus>("get_hermes_status");
      setStatus(prev => {
        if (!prev) return data;
        // 只在关键字段变化时更新
        if (prev.pty_running !== data.pty_running ||
            prev.gateway_running !== data.gateway_running ||
            prev.version !== data.version) {
          return data;
        }
        // 即使字段相同也更新，确保状态对象引用改变
        return { ...data };
      });
    } catch { /* ignore */ }
  }, [lastFetchTime]);

  const fetchInstallStatus = useCallback(async () => {
    try {
      const data = await invoke<InstallationStatus>("check_installation_status");
      setInstallStatus(data);
    } catch { /* ignore */ }
  }, []);

  const handleRunFullInstall = useCallback(async () => {
    setIsInstalling(true);
    setInstallProgress({ stage: "", progress: 0, message: "开始安装...", status: "running" });
    
    try {
      await invoke("run_full_install");
      setInstallProgress({ stage: "", progress: 100, message: "安装完成!", status: "done" });
      // 刷新状态
      setTimeout(() => {
        fetchStatus();
        fetchInstallStatus();
      }, 1000);
    } catch (err) {
      setInstallProgress({ stage: "", progress: 0, message: `安装失败: ${err}`, status: "error" });
    } finally {
      setTimeout(() => {
        setIsInstalling(false);
      }, 2000);
    }
  }, [fetchStatus, fetchInstallStatus]);

  const handleGateway = useCallback(async () => {
    try {
      if (status?.gateway_running) {
        await invoke("stop_gateway");
      } else {
        await invoke("start_gateway");
      }
      // 操作后立即刷新一次
      setTimeout(() => {
        setLastFetchTime(0);
        fetchStatus();
      }, 500);
    } catch (err) {
      console.error("Gateway operation failed:", err);
      // 即使失败也刷新状态
      setTimeout(() => {
        setLastFetchTime(0);
        fetchStatus();
      }, 500);
    }
  }, [status?.gateway_running, fetchStatus]);

  const displayVersion = status?.version || hermesVersion || "—";
  const displayPath = status?.hermes_path || hermesPath || "";

  // 使用useMemo缓存静态图标
  const playIcon = useMemo(() => (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <polygon points="5 3 19 12 5 21 5 3" />
    </svg>
  ), []);

  const chatIcon = useMemo(() => (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
    </svg>
  ), []);

  const settingsIcon = useMemo(() => (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <circle cx="12" cy="12" r="3" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </svg>
  ), []);

  const hermesIcon = useMemo(() => (
    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <path d="M12 2L2 7l10 5 10-5-10-5z" />
      <path d="M2 17l10 5 10-5" />
      <path d="M2 12l10 5 10-5" />
    </svg>
  ), []);

  const gatewayIcon = useMemo(() => (
    <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
      <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
    </svg>
  ), []);

  return (
    <div className="pt-16 px-6 pb-6 h-full overflow-y-auto">
      {/* Header */}
      <div className="flex items-center justify-between mb-8">
        <div>
          <h1 className="text-2xl font-bold text-slate-800 mb-1">{t.dashboard.title}</h1>
          <p className="text-sm text-slate-500">{t.dashboard.subtitle}</p>
        </div>
        <div className="flex items-center gap-3 text-sm text-slate-600">
          <span className={`w-2 h-2 rounded-full ${status ? "bg-emerald-500" : "bg-slate-300"}`} />
          {status ? t.dashboard.connected : t.dashboard.connecting}
        </div>
      </div>

      {/* Installation Status Banner */}
      {installStatus?.needs_setup && (
        <div className="mb-6 p-4 bg-amber-50 border border-amber-200 rounded-xl">
          <div className="flex items-start justify-between">
            <div className="flex items-start gap-3">
              <svg className="w-5 h-5 text-amber-600 mt-0.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M12 9v4" />
                <path d="M12 17h.01" />
                <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2z" />
              </svg>
              <div>
                <p className="font-semibold text-amber-800">{t.dashboard.statusCards.installPrompt}</p>
                <p className="text-sm text-amber-700">
                  仓库: {installStatus.repo_dir} | 
                  源码: {installStatus.has_source ? "✓" : "✗"} | 
                  Venv: {installStatus.has_venv ? "✓" : "✗"}
                </p>
              </div>
            </div>
            <button
              onClick={handleRunFullInstall}
              disabled={isInstalling}
              className={`px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
                isInstalling
                  ? "bg-amber-200 text-amber-600 cursor-not-allowed"
                  : "bg-amber-600 text-white hover:bg-amber-700"
              }`}
            >
              {isInstalling ? (t.dashboard.statusCards.setupBanner.installingBtn) : t.dashboard.statusCards.setupBanner.installBtn}
            </button>
          </div>
          {/* Installation Progress */}
          {installProgress && (
            <div className="mt-4">
              <div className="flex justify-between text-sm mb-1">
                <span className="text-amber-700">{installProgress.message}</span>
                <span className="text-amber-700">{installProgress.progress}%</span>
              </div>
              <div className="h-2 bg-amber-200 rounded-full overflow-hidden">
                <div
                  className={`h-full transition-all duration-300 ${
                    installProgress.status === "done" ? "bg-emerald-500" :
                    installProgress.status === "error" ? "bg-red-500" : "bg-amber-500"
                  }`}
                  style={{ width: `${installProgress.progress}%` }}
                />
              </div>
            </div>
          )}
        </div>
      )}

      {/* Status Cards */}
      <div className="grid grid-cols-2 gap-4 mb-8">
        <StatCard
          title={t.dashboard.statusCards.hermesAgent}
          value={displayVersion}
          sub={displayPath || (lang === 'zh' ? "未找到路径" : "Path not found")}
          active={!!hermesPath}
          icon={hermesIcon}
        />
        <StatCard
          title={t.dashboard.statusCards.gateway}
          value={status?.gateway_running ? t.dashboard.statusCards.running : t.dashboard.statusCards.stopped}
          sub={status?.gateway_running ? (lang === 'zh' ? "消息平台已连接" : "Platform connected") : t.dashboard.statusCards.startGateway}
          active={!!status?.gateway_running}
          onClick={!status?.gateway_running ? handleGateway : undefined}
          icon={gatewayIcon}
        />
      </div>

      {/* Quick Actions + Recent Activity */}
      <div className="grid grid-cols-2 gap-6">
        <div>
          <h2 className="text-sm font-semibold text-slate-600 uppercase tracking-wide mb-4 px-1">{t.dashboard.quickActions}</h2>
          <div className="space-y-3">
            <ActionCard
              title={t.dashboard.enterChat}
              desc={t.dashboard.enterChatDesc}
              icon={chatIcon}
              onClick={() => handleNavigate("chat")}
            />
            <ActionCard
              title={status?.gateway_running ? (lang === 'zh' ? "Gateway 已启动" : "Gateway running") : t.dashboard.statusCards.startGateway}
              desc={status?.gateway_running ? (lang === 'zh' ? "消息平台已连接" : "Platform connected") : (lang === 'zh' ? "首次使用请先在聊天中配置" : "Configure in chat first")}
              icon={playIcon}
              onClick={handleGateway}
              disabled={status?.gateway_running}
              active={status?.gateway_running}
            />
            <ActionCard
              title={t.dashboard.viewConfig}
              desc={t.dashboard.viewConfigDesc}
              icon={settingsIcon}
              onClick={() => handleNavigate("config")}
            />
          </div>
        </div>

        <div>
          <h2 className="text-sm font-semibold text-slate-600 uppercase tracking-wide mb-4 px-1">{t.dashboard.recentActivity}</h2>
          <div className="glass rounded-xl p-5 min-h-[220px] space-y-1 hover:bg-blue-50/80 hover:border-blue-200 transition-all duration-300">
            {status?.gateway_running ? (
              <>
                <ActivityItem time="14:32:01" text={t.dashboard.gatewayOnline} type="success" />
                <ActivityItem time="14:32:05" text={t.dashboard.sessionCreated} type="info" />
                <ActivityItem time="14:35:12" text={t.dashboard.messageReceived} type="info" />
              </>
            ) : (
              <div className="flex items-center justify-center h-full text-sm text-slate-400">
                <div className="text-center">
                  <svg className="mx-auto mb-3 opacity-40" width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                    <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
                  </svg>
                  {t.dashboard.noActivity}
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
