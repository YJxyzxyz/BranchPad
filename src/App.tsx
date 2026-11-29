import { useCallback, useEffect, useState } from "react";
import {
  isDesktopRuntime,
  readDesktopCapabilities,
  type DesktopCapabilities,
} from "./desktop";

type CapabilityLoadResult = {
  desktop: boolean;
  capabilities: DesktopCapabilities | null;
  error: string | null;
};

async function loadCapabilities(): Promise<CapabilityLoadResult> {
  const desktop = isDesktopRuntime();
  try {
    return {
      desktop,
      capabilities: await readDesktopCapabilities(),
      error: null,
    };
  } catch (reason) {
    return {
      desktop,
      capabilities: null,
      error: reason instanceof Error ? reason.message : String(reason),
    };
  }
}

function App() {
  const [desktop, setDesktop] = useState(isDesktopRuntime);
  const [capabilities, setCapabilities] = useState<DesktopCapabilities | null>(
    null,
  );
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const applyResult = useCallback((result: CapabilityLoadResult) => {
    setDesktop(result.desktop);
    setCapabilities(result.capabilities);
    setError(result.error);
    setLoading(false);
  }, []);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    applyResult(await loadCapabilities());
  }, [applyResult]);

  useEffect(() => {
    let active = true;
    void loadCapabilities().then((result) => {
      if (active) {
        applyResult(result);
      }
    });
    return () => {
      active = false;
    };
  }, [applyResult]);

  return (
    <main className="shell">
      <header className="hero">
        <span className="eyebrow">LOCAL-FIRST · M0</span>
        <h1>每个 Git 分支，都有自己的工作抽屉。</h1>
        <p>
          当前构建仅验证桌面能力、Git 只读检测与本地数据安全，尚不是完整 MVP。
        </p>
      </header>

      <section aria-labelledby="runtime-title" className="panel">
        <div className="section-heading">
          <div>
            <span className="label">运行环境</span>
            <h2 id="runtime-title">
              {desktop ? "Tauri 桌面运行时" : "浏览器预览"}
            </h2>
          </div>
          <button
            disabled={loading}
            onClick={() => void refresh()}
            type="button"
          >
            {loading ? "正在检查…" : "重新检查"}
          </button>
        </div>

        {!desktop && (
          <p className="notice">
            浏览器预览只验证界面。快捷键、托盘和真实桌面启动必须通过 Tauri
            另行验收。
          </p>
        )}
        {error && <p role="alert">桌面能力读取失败：{error}</p>}
        {capabilities && (
          <dl className="capabilities">
            <div>
              <dt>全局快捷键 Ctrl+Alt+B</dt>
              <dd data-available={capabilities.globalShortcut.available}>
                {capabilities.globalShortcut.available ? "已注册" : "不可用"}
                {" · "}
                {capabilities.globalShortcut.detail}
              </dd>
            </div>
            <div>
              <dt>系统托盘</dt>
              <dd data-available={capabilities.tray.available}>
                {capabilities.tray.available ? "已创建" : "不可用"}
                {" · "}
                {capabilities.tray.detail}
              </dd>
            </div>
            <div>
              <dt>应用数据目录</dt>
              <dd>{capabilities.appDataDir}</dd>
            </div>
            <div>
              <dt>不可用时的入口</dt>
              <dd>{capabilities.fallback}</dd>
            </div>
          </dl>
        )}
      </section>

      <section className="panel boundaries" aria-labelledby="boundary-title">
        <span className="label">本阶段边界</span>
        <h2 id="boundary-title">只验证基础，不越过产品边界</h2>
        <ul>
          <li>Git 检测只执行只读查询，分支变化由测试夹具从外部触发。</li>
          <li>Markdown 通过同目录临时文件原子替换，失败不覆盖旧版本。</li>
          <li>数据位于系统应用数据目录，不写入受管仓库，不发起网络请求。</li>
        </ul>
      </section>
    </main>
  );
}

export default App;
