import { App as AntApp, ConfigProvider } from "antd";
import type { ReactNode } from "react";
import { ContextMenuManager } from "./context-menu/ContextMenuManager";

export function Root(): ReactNode {
  return (
    <ConfigProvider
      theme={{
        token: {
          borderRadius: 8,
          colorPrimary: "#087d8f",
          fontFamily: 'Inter, "Segoe UI", "Microsoft YaHei UI", "Microsoft YaHei", system-ui, sans-serif'
        }
      }}
    >
      <AntApp>
        <ContextMenuManager />
      </AntApp>
    </ConfigProvider>
  );
}
