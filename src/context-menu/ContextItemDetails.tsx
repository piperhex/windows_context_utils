import { DeleteOutlined, EyeInvisibleOutlined, EyeOutlined } from "@ant-design/icons";
import { Button, Descriptions, Space, Typography } from "antd";
import type { ReactNode, RefObject } from "react";
import type { ContextItem } from "./types";
import { detailValue } from "./utils";

const { Text, Title } = Typography;

interface ContextItemDetailsProps {
  item: ContextItem;
  editorScrollRef: RefObject<HTMLDivElement | null>;
  onDelete: () => void;
  onToggleEnabled: () => void;
}

export function ContextItemDetails({
  item,
  editorScrollRef,
  onDelete,
  onToggleEnabled
}: ContextItemDetailsProps): ReactNode {
  const command = item.command || item.executablePath || item.filePath;
  const detailItems = [
    item.typeLabel && { key: "type", label: "类型", children: detailValue(item.typeLabel) },
    item.targetLabel && { key: "scope", label: "范围", children: detailValue(item.targetLabel) },
    item.sourceLabel && { key: "source", label: "来源", children: detailValue(item.sourceLabel) },
    item.verbKey && { key: "verb", label: "键名", children: detailValue(item.verbKey, true) },
    item.guid && { key: "guid", label: "GUID", children: detailValue(item.guid, true) },
    command && { key: "command", label: "命令", children: detailValue(command, true) },
    item.filePath && { key: "file", label: "文件", children: detailValue(item.filePath, true) },
    item.registryPath && { key: "registry", label: "位置", children: detailValue(item.registryPath, true) },
    { key: "status", label: "状态", children: detailValue(item.disabled ? "已禁用" : "已启用") },
    item.notes && { key: "notes", label: "备注", children: detailValue(item.notes) }
  ].filter(Boolean) as Array<{ key: string; label: string; children: ReactNode }>;

  return (
    <div className="details-panel">
      <div className="editor-head">
        <div>
          <Title level={2}>{item.label || item.verbKey}</Title>
          <Text className="registry-path">{item.registryPath}</Text>
        </div>
        <Space>
          <Button
            disabled={!item.canToggle}
            icon={item.disabled ? <EyeOutlined /> : <EyeInvisibleOutlined />}
            onClick={onToggleEnabled}
          >
            {item.disabled ? "启用" : "禁用"}
          </Button>
          <Button danger disabled={!item.canDelete} icon={<DeleteOutlined />} onClick={onDelete}>
            删除
          </Button>
        </Space>
      </div>
      <div className="editor-scroll" ref={editorScrollRef}>
        <Descriptions bordered column={1} items={detailItems} size="middle" />
      </div>
    </div>
  );
}
