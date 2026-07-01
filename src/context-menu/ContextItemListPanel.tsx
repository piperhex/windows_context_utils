import { InboxOutlined } from "@ant-design/icons";
import { Card, Empty, List, Select, Spin, Typography } from "antd";
import type { ReactNode } from "react";
import { ContextItemListRow } from "./ContextItemListRow";
import type { ContextItem, TargetScopeFilter } from "./types";

const { Text } = Typography;

interface ScopeSelectOption {
  value: TargetScopeFilter;
  label: string;
}

interface ContextItemListPanelProps {
  loading: boolean;
  filteredItems: ContextItem[];
  selectedId: string;
  targetScope: TargetScopeFilter;
  scopeSelectOptions: ScopeSelectOption[];
  onTargetScopeChange: (scope: TargetScopeFilter) => void;
  onChooseItem: (item: ContextItem) => void;
}

export function ContextItemListPanel({
  loading,
  filteredItems,
  selectedId,
  targetScope,
  scopeSelectOptions,
  onTargetScopeChange,
  onChooseItem
}: ContextItemListPanelProps): ReactNode {
  return (
    <Card
      className="list-panel"
      styles={{ body: { padding: 0, minHeight: 0, flex: 1, overflow: "hidden" } }}
      title={
        <div className="list-title-bar">
          <span className="list-title-text">菜单项</span>
          <Select
            aria-label="目标范围"
            className="list-scope-select"
            options={scopeSelectOptions}
            value={targetScope}
            onChange={onTargetScopeChange}
          />
        </div>
      }
      extra={<Text strong>{filteredItems.length}</Text>}
    >
      <Spin spinning={loading}>
        <div className="item-list">
          {filteredItems.length ? (
            <List
              dataSource={filteredItems}
              renderItem={(item) => (
                <ContextItemListRow item={item} selected={item.id === selectedId} onChoose={onChooseItem} />
              )}
              split={false}
            />
          ) : (
            <Empty description="没有匹配条目" image={<InboxOutlined className="empty-icon" />} />
          )}
        </div>
      </Spin>
    </Card>
  );
}
