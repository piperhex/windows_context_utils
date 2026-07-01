import { SettingOutlined, ToolOutlined } from "@ant-design/icons";
import { Layout, Menu, Typography } from "antd";
import { useMemo, type ReactNode } from "react";
import { filters, type FilterId } from "./constants";
import type { ActiveView } from "./types";

const { Sider } = Layout;
const { Text, Title } = Typography;

interface SidebarProps {
  activeView: ActiveView;
  filterId: FilterId;
  itemCount: number;
  managedCount: number;
  disabledCount: number;
  onSelectManagerFilter: (filterId: FilterId) => void;
  onSelectSettings: () => void;
}

export function Sidebar({
  activeView,
  filterId,
  itemCount,
  managedCount,
  disabledCount,
  onSelectManagerFilter,
  onSelectSettings
}: SidebarProps): ReactNode {
  const sidebarItems = useMemo(
    () => [
      ...filters.map((filter) => ({
        key: filter.id,
        icon: filter.icon,
        label: filter.label
      })),
      {
        key: "settings",
        icon: <SettingOutlined />,
        label: "设置"
      }
    ],
    []
  );

  return (
    <Sider className="sidebar" theme="light" width={248}>
      <div className="brand">
        <div className="brand-mark">
          <ToolOutlined />
        </div>
        <div>
          <Title level={1}>右键菜单管理器</Title>
          <Text>Windows Explorer</Text>
        </div>
      </div>

      <Menu
        className="filter-menu"
        items={sidebarItems}
        mode="inline"
        onClick={({ key }) => {
          if (key === "settings") {
            onSelectSettings();
            return;
          }
          onSelectManagerFilter(key as FilterId);
        }}
        selectedKeys={[activeView === "settings" ? "settings" : filterId]}
      />

      <div className="stats">
        <div>
          <strong>{itemCount}</strong>
          <span>条目</span>
        </div>
        <div>
          <strong>{managedCount}</strong>
          <span>本工具</span>
        </div>
        <div>
          <strong>{disabledCount}</strong>
          <span>禁用</span>
        </div>
      </div>
    </Sider>
  );
}
