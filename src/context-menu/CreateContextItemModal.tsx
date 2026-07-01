import { RollbackOutlined, SaveOutlined } from "@ant-design/icons";
import { Button, Form, Modal, Space, Typography } from "antd";
import type { ReactNode, RefObject } from "react";
import { ContextItemFormFields } from "./ContextItemFormFields";
import type { ContextItemInput } from "./types";

const { Text, Title } = Typography;

interface CreateContextItemModalProps {
  open: boolean;
  form: ContextItemInput;
  dirty: boolean;
  previewCommand: string;
  createFormScrollRef: RefObject<HTMLDivElement | null>;
  onCancel: () => void;
  onChangeForm: (patch: Partial<ContextItemInput>) => void;
  onChooseProgram: () => void;
  onChooseIcon: () => void;
  onSave: () => void;
  onReset: () => void;
}

export function CreateContextItemModal({
  open,
  form,
  dirty,
  previewCommand,
  createFormScrollRef,
  onCancel,
  onChangeForm,
  onChooseProgram,
  onChooseIcon,
  onSave,
  onReset
}: CreateContextItemModalProps): ReactNode {
  return (
    <Modal className="create-modal" footer={null} onCancel={onCancel} open={open} title={null} width={760}>
      <Form className="editor-form create-form" layout="vertical" onFinish={onSave}>
        <div className="editor-head">
          <div>
            <Title level={2}>新建菜单项</Title>
            <Text className="registry-path">HKCU\Software\Classes</Text>
          </div>
          <Space className="editor-actions" wrap>
            <Button disabled={!dirty} icon={<RollbackOutlined />} onClick={onReset}>
              还原
            </Button>
            <Button htmlType="submit" icon={<SaveOutlined />} type="primary">
              保存
            </Button>
          </Space>
        </div>

        <div className="create-form-scroll" ref={createFormScrollRef}>
          <ContextItemFormFields
            commandPreview={previewCommand}
            form={form}
            onChange={onChangeForm}
            onChooseIcon={onChooseIcon}
            onChooseProgram={onChooseProgram}
          />
        </div>
      </Form>
    </Modal>
  );
}
