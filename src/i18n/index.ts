export type Language = 'zh' | 'en';

export interface Translations {
  common: {
    next: string;
    previous: string;
    done: string;
    cancel: string;
    save: string;
    loading: string;
    error: string;
    success: string;
  };
  dashboard: {
    title: string;
    subtitle: string;
    config: string;
    chat: string;
    logs: string;
    connected: string;
    connecting: string;
    statusCards: {
      hermesAgent: string;
      gateway: string;
      running: string;
      stopped: string;
      startGateway: string;
      stopGateway: string;
      startChat: string;
      stopChat: string;
      installPrompt: string;
      setupBanner: {
        title: string;
        description: string;
        installBtn: string;
        installingBtn: string;
        status: {
          starting: string;
          done: string;
        };
      };
    };
    quickActions: string;
    recentActivity: string;
    enterChat: string;
    enterChatDesc: string;
    viewConfig: string;
    viewConfigDesc: string;
    noActivity: string;
    gatewayOnline: string;
    sessionCreated: string;
    messageReceived: string;
  };
  config: {
    title: string;
    model: string;
    agent: string;
    display: string;
    saveConfig: string;
    configSaved: string;
    apiKey: string;
    apiKeyPlaceholder: string;
    provider: string;
    providers: {
      openrouter: string;
      anthropic: string;
      openai: string;
      deepseek: string;
      google: string;
    };
    theme: string;
    themeOptions: {
      light: string;
      dark: string;
      system: string;
    };
  };
  chat: {
    title: string;
    placeholder: string;
    send: string;
    starting: string;
    notRunning: string;
    startChat: string;
    stopChat: string;
    systemMessage: string;
  };
  logs: {
    title: string;
    loadingLogs: string;
    noLogs: string;
    filter: string;
    clear: string;
    autoScroll: string;
  };
  installWizard: {
    title: string;
    subtitle: string;
    welcome: {
      title: string;
      subtitle: string;
      instructions: {
        title: string;
        lines: string[];
      };
      startBtn: string;
      alreadyInstalledBtn: string;
      features: string[];
    };
    configure: {
      title: string;
      systemEnv: string;
      aiProvider: string;
      apiKeyLabel: string;
      apiKeyPlaceholder: string;
      checkItems: {
        python: string;
        git: string;
        node: string;
        uv: string;
        hermes: string;
      };
      ready: string;
      needsSetup: string;
      version: string;
      installBtn: string;
      continueBtn: string;
    };
    installing: {
      title: string;
      inProgress: string;
      logTitle: string;
      logEmpty: string;
    };
    done: {
      title: string;
      subtitle: string;
      startBtn: string;
    };
  };
  language: {
    zh: string;
    en: string;
  };
}

export const translations: Record<Language, Translations> = {
  zh: {
    common: {
      next: '下一步',
      previous: '上一步',
      done: '完成',
      cancel: '取消',
      save: '保存',
      loading: '加载中...',
      error: '错误',
      success: '成功',
    },
    dashboard: {
      title: '控制台',
      subtitle: 'Hermes Agent 状态概览',
      config: '配置',
      chat: '对话',
      logs: '日志',
      connected: '已连接',
      connecting: '连接中...',
      statusCards: {
        hermesAgent: 'Hermes Agent',
        gateway: 'Gateway',
        running: '运行中',
        stopped: '已停止',
        startGateway: '启动网关',
        stopGateway: '停止网关',
        startChat: '开始对话',
        stopChat: '结束对话',
        installPrompt: '需要完成配置',
        setupBanner: {
          title: '需要完成配置',
          description: 'Hermes 仓库已解压，但尚未完成安装配置',
          installBtn: '开始安装',
          installingBtn: '安装中...',
          status: {
            starting: '开始安装...',
            done: '安装完成！',
          },
        },
      },
      quickActions: '快捷操作',
      recentActivity: '最近活动',
      enterChat: '进入聊天',
      enterChatDesc: '与 Hermes 对话交流',
      viewConfig: '查看配置',
      viewConfigDesc: '首次使用请先配置 AI 模型',
      noActivity: '启动 Gateway 后显示活动',
      gatewayOnline: 'Gateway 已上线',
      sessionCreated: 'Session 已创建',
      messageReceived: '收到用户消息',
    },
    config: {
      title: '配置',
      model: '模型',
      agent: '代理',
      display: '显示',
      saveConfig: '保存配置',
      configSaved: '配置已保存',
      apiKey: 'API Key',
      apiKeyPlaceholder: '输入您的 API Key',
      provider: 'AI 提供商',
      providers: {
        openrouter: 'OpenRouter（推荐）',
        anthropic: 'Anthropic Claude',
        openai: 'OpenAI',
        deepseek: 'DeepSeek',
        google: 'Google Gemini',
      },
      theme: '主题',
      themeOptions: {
        light: '浅色',
        dark: '深色',
        system: '跟随系统',
      },
    },
    chat: {
      title: '对话',
      placeholder: '输入消息...',
      send: '发送',
      starting: '正在启动 Hermes CLI...',
      notRunning: 'Hermes 未运行',
      startChat: '开始对话',
      stopChat: '停止对话',
      systemMessage: '这是系统消息',
    },
    logs: {
      title: '日志',
      loadingLogs: '正在加载日志...',
      noLogs: '暂无日志',
      filter: '筛选',
      clear: '清空',
      autoScroll: '自动滚动',
    },
    installWizard: {
      title: '安装向导',
      subtitle: 'Hermes Agent 的 Windows 桌面伴侣',
      welcome: {
        title: 'MyHermes',
        subtitle: 'Hermes Agent 的 Windows 桌面伴侣。一键安装、终端、监控、配置。',
        instructions: {
          title: '安装说明：',
          lines: [
            '安装过程中会自动安装缺少的依赖（Python、Git、Node.js）',
            '期间会弹出几次终端窗口，请不要关闭',
            '建议提前关闭杀毒软件，防止安装被拦截',
            '如遇报错，请关闭程序后重新运行即可',
          ],
        },
        startBtn: '开始安装',
        alreadyInstalledBtn: '已安装 Hermes？直接进入 →',
        features: ['引导安装', '自动检测', '开箱即用'],
      },
      configure: {
        title: '系统检测',
        systemEnv: '系统环境',
        aiProvider: 'AI 提供商',
        apiKeyLabel: 'API Key',
        apiKeyPlaceholder: 'API Key（可选，稍后可改）',
        checkItems: {
          python: 'Python',
          git: 'Git',
          node: 'Node.js',
          uv: 'uv',
          hermes: 'Hermes Agent',
        },
        ready: '已就绪',
        needsSetup: '仓库已解压，需要安装',
        version: '版本',
        installBtn: '开始安装',
        continueBtn: 'Hermes 已安装，进入',
      },
      installing: {
        title: '安装中',
        inProgress: '进行中...',
        logTitle: '安装日志',
        logEmpty: '等待安装开始...',
      },
      done: {
        title: '一切就绪',
        subtitle: 'Hermes Agent 已安装完成，可以开始使用了。',
        startBtn: '开始使用',
      },
    },
    language: {
      zh: '中文',
      en: 'English',
    },
  },
  en: {
    common: {
      next: 'Next',
      previous: 'Previous',
      done: 'Done',
      cancel: 'Cancel',
      save: 'Save',
      loading: 'Loading...',
      error: 'Error',
      success: 'Success',
    },
    dashboard: {
      title: 'Dashboard',
      subtitle: 'Hermes Agent Status Overview',
      config: 'Config',
      chat: 'Chat',
      logs: 'Logs',
      connected: 'Connected',
      connecting: 'Connecting...',
      statusCards: {
        hermesAgent: 'Hermes Agent',
        gateway: 'Gateway',
        running: 'Running',
        stopped: 'Stopped',
        startGateway: 'Start Gateway',
        stopGateway: 'Stop Gateway',
        startChat: 'Start Chat',
        stopChat: 'Stop Chat',
        installPrompt: 'Setup Required',
        setupBanner: {
          title: 'Setup Required',
          description: 'Hermes repository extracted but needs setup',
          installBtn: 'Start Install',
          installingBtn: 'Installing...',
          status: {
            starting: 'Starting install...',
            done: 'Installation complete!',
          },
        },
      },
      quickActions: 'Quick Actions',
      recentActivity: 'Recent Activity',
      enterChat: 'Enter Chat',
      enterChatDesc: 'Chat with Hermes',
      viewConfig: 'View Config',
      viewConfigDesc: 'Configure AI model on first use',
      noActivity: 'Activity displays after Gateway starts',
      gatewayOnline: 'Gateway online',
      sessionCreated: 'Session created',
      messageReceived: 'Message received',
    },
    config: {
      title: 'Configuration',
      model: 'Model',
      agent: 'Agent',
      display: 'Display',
      saveConfig: 'Save Config',
      configSaved: 'Config saved',
      apiKey: 'API Key',
      apiKeyPlaceholder: 'Enter your API Key',
      provider: 'AI Provider',
      providers: {
        openrouter: 'OpenRouter (Recommended)',
        anthropic: 'Anthropic Claude',
        openai: 'OpenAI',
        deepseek: 'DeepSeek',
        google: 'Google Gemini',
      },
      theme: 'Theme',
      themeOptions: {
        light: 'Light',
        dark: 'Dark',
        system: 'System',
      },
    },
    chat: {
      title: 'Chat',
      placeholder: 'Type a message...',
      send: 'Send',
      starting: 'Starting Hermes CLI...',
      notRunning: 'Hermes not running',
      startChat: 'Start Chat',
      stopChat: 'Stop Chat',
      systemMessage: 'This is a system message',
    },
    logs: {
      title: 'Logs',
      loadingLogs: 'Loading logs...',
      noLogs: 'No logs available',
      filter: 'Filter',
      clear: 'Clear',
      autoScroll: 'Auto scroll',
    },
    installWizard: {
      title: 'Install Wizard',
      subtitle: 'Windows Desktop Companion for Hermes Agent',
      welcome: {
        title: 'MyHermes',
        subtitle: 'Windows desktop companion for Hermes Agent. One-click install, terminal, monitoring, and configuration.',
        instructions: {
          title: 'Installation Instructions:',
          lines: [
            'Missing dependencies (Python, Git, Node.js) will be installed automatically',
            'Terminal windows will appear during installation, please do not close them',
            'It is recommended to disable antivirus software to prevent installation blocks',
            'If errors occur, close the program and run again',
          ],
        },
        startBtn: 'Start Installation',
        alreadyInstalledBtn: 'Already installed? Continue →',
        features: ['Guided Install', 'Auto Detection', 'Ready to Use'],
      },
      configure: {
        title: 'System Detection',
        systemEnv: 'System Environment',
        aiProvider: 'AI Provider',
        apiKeyLabel: 'API Key',
        apiKeyPlaceholder: 'API Key (optional, can be changed later)',
        checkItems: {
          python: 'Python',
          git: 'Git',
          node: 'Node.js',
          uv: 'uv',
          hermes: 'Hermes Agent',
        },
        ready: 'Ready',
        needsSetup: 'Repo extracted, needs setup',
        version: 'Version',
        installBtn: 'Start Installation',
        continueBtn: 'Hermes installed, continue',
      },
      installing: {
        title: 'Installing',
        inProgress: 'In progress...',
        logTitle: 'Installation Log',
        logEmpty: 'Waiting for installation to start...',
      },
      done: {
        title: 'All Set',
        subtitle: 'Hermes Agent has been installed successfully. Ready to use.',
        startBtn: 'Get Started',
      },
    },
    language: {
      zh: '中文',
      en: 'English',
    },
  },
};

const LANGUAGE_KEY = 'myhermes_language';

export function detectSystemLanguage(): Language {
  try {
    const navLang = navigator.language.toLowerCase();
    if (navLang.startsWith('zh')) {
      return 'zh';
    }
    return 'en';
  } catch {
    return 'en';
  }
}

export function getStoredLanguage(): Language {
  try {
    const stored = localStorage.getItem(LANGUAGE_KEY);
    if (stored && (stored === 'zh' || stored === 'en')) {
      return stored;
    }
  } catch {
    // Fall through
  }
  return detectSystemLanguage();
}

export function setStoredLanguage(lang: Language) {
  try {
    localStorage.setItem(LANGUAGE_KEY, lang);
  } catch {
    // Ignore
  }
}
