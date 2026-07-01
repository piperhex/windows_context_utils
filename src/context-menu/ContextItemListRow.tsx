import { List, Tag } from "antd";
import type { ReactNode } from "react";
import type { ContextItem } from "./types";
import { itemIcon } from "./utils";

interface ContextItemListRowProps {
  item: ContextItem;
  selected: boolean;
  onChoose: (item: ContextItem) => void;
}

export function ContextItemListRow({ item, selected, onChoose }: ContextItemListRowProps): ReactNode {
  return (
    <List.Item className="menu-list-row">
      <button
        className={`item-button ${selected ? "selected" : ""}`}
        type="button"
        onClick={() => onChoose(item)}
      >
        <span className="item-icon">{itemIcon(item)}</span>
        <span className="item-body">
          <span className="item-title">{item.label || item.verbKey}</span>
          <span className="item-subtitle">
            {item.typeLabel} · {item.targetLabel} · {item.sourceLabel}
          </span>
        </span>
        <span className="item-badges">
          {item.managed ? <Tag color="success">托管</Tag> : <Tag>{item.sourceLabel}</Tag>}
          {item.disabled ? <Tag color="warning">禁用</Tag> : null}
        </span>
      </button>
    </List.Item>
  );
}
