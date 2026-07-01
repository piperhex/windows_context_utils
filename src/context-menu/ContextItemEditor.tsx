import { DeleteOutlined, EyeInvisibleOutlined, EyeOutlined, InboxOutlined, RollbackOutlined, SaveOutlined } from "@ant-design/icons";
import { Button, Empty, Form, Space, Typography } from "antd";
import type { ReactNode, RefObject } from "react";
import { ContextItemDetails } from "./ContextItemDetails";
import { ContextItemFormFields } from "./ContextItemFormFields";
import type { ContextItem, ContextItemInput } from "./types";
import { isEditableShell } from "./utils";

const { Text, Title } = Typography;

interface ContextItemEditorProps {
  selectedItem: ContextItem | undefined;
  form: ContextItemInput;
  dirty: boolean;
  previewCommand: string;
  editorScrollRef: RefObject<HTMLDivElement | null>;
  onChangeForm: (patch: Partial<ContextItemInput>) => void;
  onChooseProgram: () => void;
  onChooseIcon: () => void;
  onSave: () => void;
  onReset: () => void;
  onDelete: () => void;
  onToggleEnabled: () => void;
}

export function ContextItemEditor({
  selectedItem,
  form,
  dirty,
  previewCommand,
  editorScrollRef,
  onChangeForm,
  onChooseProgram,
  onChooseIcon,
  onSave,
  onReset,
  onDelete,
  onToggleEnabled
}: ContextItemEditorProps): ReactNode {
  if (selectedItem && !isEditableShell(selectedItem)) {
    return (
      <ContextItemDetails
        editorScrollRef={editorScrollRef}
        item={selectedItem}
        onDelete={onDelete}
        onToggleEnabled={onToggleEnabled}
      />
    );
  }

  if (!selectedItem) {
    return (
      <div className="details-panel empty-editor">
        <Empty description="选择左侧菜单项，或点击右上角新建" image={<InboxOutlined className="empty-icon" />} />
      </div>
    );
  }

  return (
    <Form className="editor-form" layout="vertical" onFinish={onSave}>
      <div className="editor-head">
        <div>
          <Title level={2}>编辑菜单项</Title>
          <Text className="registry-path">{selectedItem.registryPath}</Text>
        </div>
        <Space className="editor-actions" wrap>
          <Button disabled={!dirty} icon={<RollbackOutlined />} onClick={onReset}>
            还原
          </Button>
          <Button htmlType="submit" icon={<SaveOutlined />} type="primary">
            保存
          </Button>
          <Button
            disabled={!selectedItem.canToggle}
            icon={form.disabled ? <EyeOutlined /> : <EyeInvisibleOutlined />}
            onClick={onToggleEnabled}
          >
            {form.disabled ? "启用" : "禁用"}
          </Button>
          <Button danger disabled={!selectedItem.canDelete} icon={<DeleteOutlined />} onClick={onDelete}>
            删除
          </Button>
        </Space>
      </div>

      <div className="editor-scroll" ref={editorScrollRef}>
        <ContextItemFormFields
          commandPreview={previewCommand}
          form={form}
          onChange={onChangeForm}
          onChooseIcon={onChooseIcon}
          onChooseProgram={onChooseProgram}
        />
      </div>
    </Form>
  );
}
