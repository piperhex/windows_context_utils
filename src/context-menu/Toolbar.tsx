import { PlusOutlined, ReloadOutlined, SearchOutlined } from "@ant-design/icons";
import { Button, Input, Layout, Space, Tooltip, Typography } from "antd";
import type { ReactNode } from "react";

const { Header } = Layout;
const { Text, Title } = Typography;

interface ManagerToolbarProps {
  query: string;
  loading: boolean;
  onQueryChange: (query: string) => void;
  onRefresh: () => void;
  onCreate: () => void;
}

export function ManagerToolbar({
  query,
  loading,
  onQueryChange,
  onRefresh,
  onCreate
}: ManagerToolbarProps): ReactNode {
  return (
    <Header className="toolbar">
      <div className="toolbar-filters">
        <Input
          allowClear
          className="search-input"
          placeholder="搜索菜单、类型、范围、命令、注册表路径、GUID"
          prefix={<SearchOutlined />}
          value={query}
          onChange={(event) => onQueryChange(event.target.value)}
        />
      </div>
      <Space>
        <Tooltip title="刷新">
          <Button icon={<ReloadOutlined />} loading={loading} onClick={onRefresh} />
        </Tooltip>
        <Button icon={<PlusOutlined />} type="primary" onClick={onCreate}>
          新建
        </Button>
      </Space>
    </Header>
  );
}

export function SettingsToolbar(): ReactNode {
  return (
    <Header className="toolbar">
      <div className="toolbar-heading">
        <Title level={2}>设置</Title>
        <Text>Windows Explorer</Text>
      </div>
    </Header>
  );
}
