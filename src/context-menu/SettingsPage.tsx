import { MenuOutlined, ReloadOutlined, WindowsOutlined } from "@ant-design/icons";
import { invoke } from "@tauri-apps/api/core";
import { Button, Card, Layout, Segmented, Space, Tag, Tooltip, Typography } from "antd";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { ExplorerContextMenuMode, ExplorerContextMenuSettings, Notify } from "./types";

const { Content } = Layout;
const { Text, Title } = Typography;

interface SettingsPageProps {
  notify: Notify;
  requireTauriRuntime: () => boolean;
}

export function SettingsPage({ notify, requireTauriRuntime }: SettingsPageProps): ReactNode {
  const [settings, setSettings] = useState<ExplorerContextMenuSettings | null>(null);
  const [mode, setMode] = useState<ExplorerContextMenuMode>("default");
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);

  const currentMode: ExplorerContextMenuMode = settings?.classicEnabled ? "classic" : "default";
  const hasPendingChange = Boolean(settings && mode !== currentMode);

  const loadSettings = useCallback(async () => {
    if (!requireTauriRuntime()) return;

    setLoading(true);
    try {
      const next = await invoke<ExplorerContextMenuSettings>("get_explorer_context_menu_settings");
      setSettings(next);
      setMode(next.classicEnabled ? "classic" : "default");
    } catch (error) {
      notify(String(error), "error");
    } finally {
      setLoading(false);
    }
  }, [notify, requireTauriRuntime]);

  useEffect(() => {
    void loadSettings();
  }, [loadSettings]);

  const applySettings = useCallback(async () => {
    if (!requireTauriRuntime()) return;

    setSaving(true);
    try {
      const next = await invoke<ExplorerContextMenuSettings>("set_explorer_context_menu_classic", {
        enabled: mode === "classic",
        restartExplorer: true
      });
      setSettings(next);
      setMode(next.classicEnabled ? "classic" : "default");
      notify(next.classicEnabled ? "已启用经典完整右键菜单" : "已恢复 Win11 默认右键菜单", "success");
    } catch (error) {
      notify(String(error), "error");
    } finally {
      setSaving(false);
    }
  }, [mode, notify, requireTauriRuntime]);

  return (
    <Content className="settings-workspace">
      <Card className="settings-panel" styles={{ body: { padding: 0 } }}>
        <div className="settings-content">
          <div className="editor-head">
            <div>
              <Title level={2}>Windows 11 右键菜单</Title>
              <Text className="registry-path">
                {settings?.registryPath ??
                  "HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32"}
              </Text>
            </div>
            <Tag color={settings?.classicEnabled ? "blue" : "default"}>
              {settings ? (settings.classicEnabled ? "经典完整" : "Win11 默认") : "未读取"}
            </Tag>
          </div>

          <div className="settings-control-row">
            <Segmented
              className="mode-segmented"
              disabled={!settings || loading || saving}
              options={[
                { label: "Win11 默认", value: "default" },
                { label: "经典完整", value: "classic" }
              ]}
              value={mode}
              onChange={(value) => setMode(value as ExplorerContextMenuMode)}
            />
            <Space className="settings-actions" wrap>
              <Tooltip title="刷新">
                <Button icon={<ReloadOutlined />} loading={loading} onClick={() => void loadSettings()} />
              </Tooltip>
              <Button
                disabled={!hasPendingChange}
                icon={mode === "classic" ? <MenuOutlined /> : <WindowsOutlined />}
                loading={saving}
                type="primary"
                onClick={() => void applySettings()}
              >
                应用并重启 Explorer
              </Button>
            </Space>
          </div>
        </div>
      </Card>
    </Content>
  );
}
