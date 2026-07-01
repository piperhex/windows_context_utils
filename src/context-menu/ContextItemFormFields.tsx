import { FolderOpenOutlined, PictureOutlined } from "@ant-design/icons";
import { Button, Checkbox, Form, Input, Select, Space, Tag, Tooltip } from "antd";
import type { ReactNode } from "react";
import { targetOptions } from "./constants";
import type { ContextItemInput, Position } from "./types";
import { tokenFor } from "./utils";

interface ContextItemFormFieldsProps {
  form: ContextItemInput;
  commandPreview: string;
  onChange: (patch: Partial<ContextItemInput>) => void;
  onChooseProgram: () => void;
  onChooseIcon: () => void;
}

export function ContextItemFormFields({
  form,
  commandPreview,
  onChange,
  onChooseProgram,
  onChooseIcon
}: ContextItemFormFieldsProps): ReactNode {
  return (
    <>
      <div className="form-grid">
        <Form.Item label="菜单名称" required>
          <Input
            placeholder="例如：用 VS Code 打开"
            value={form.label}
            onChange={(event) => onChange({ label: event.target.value })}
          />
        </Form.Item>
        <Form.Item label="目标范围">
          <Select
            options={targetOptions.map((option) => ({ value: option.kind, label: option.label }))}
            value={form.targetKind}
            onChange={(value) => onChange({ targetKind: value })}
          />
        </Form.Item>
        {form.targetKind === "extension" ? (
          <Form.Item label="扩展名" required>
            <Input
              placeholder=".txt"
              value={form.targetValue}
              onChange={(event) => onChange({ targetValue: event.target.value })}
            />
          </Form.Item>
        ) : null}
        <Form.Item label="位置">
          <Select
            options={[
              { value: "", label: "默认" },
              { value: "Top", label: "顶部" },
              { value: "Bottom", label: "底部" }
            ]}
            value={form.position}
            onChange={(value) => onChange({ position: value as Position })}
          />
        </Form.Item>
      </div>

      <Form.Item label="程序或命令" required>
        <Space.Compact block>
          <Input
            placeholder="C:\\Program Files\\App\\app.exe"
            value={form.executablePath}
            onChange={(event) => onChange({ executablePath: event.target.value })}
          />
          <Tooltip title="选择程序">
            <Button icon={<FolderOpenOutlined />} onClick={onChooseProgram} />
          </Tooltip>
        </Space.Compact>
      </Form.Item>

      <Form.Item label="参数">
        <Input
          placeholder="{target}"
          value={form.arguments}
          onChange={(event) => onChange({ arguments: event.target.value })}
        />
      </Form.Item>

      <Form.Item label="图标">
        <Space.Compact block>
          <Input
            placeholder="留空使用程序图标"
            value={form.icon}
            onChange={(event) => onChange({ icon: event.target.value })}
          />
          <Tooltip title="选择图标">
            <Button icon={<PictureOutlined />} onClick={onChooseIcon} />
          </Tooltip>
        </Space.Compact>
      </Form.Item>

      <Space className="toggles" wrap>
        <Checkbox checked={form.extended} onChange={(event) => onChange({ extended: event.target.checked })}>
          Shift 扩展菜单
        </Checkbox>
        <Checkbox checked={form.disabled} onChange={(event) => onChange({ disabled: event.target.checked })}>
          禁用
        </Checkbox>
      </Space>

      <div className="preview">
        <div>
          <span>命令预览</span>
          <code>{commandPreview}</code>
        </div>
        <Tag>{tokenFor(form.targetKind)}</Tag>
      </div>
    </>
  );
}
