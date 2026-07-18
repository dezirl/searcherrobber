import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { getResumeText, hhImportFirstResume, saveResumeText } from "../lib/api";

export default function ResumePage() {
  const qc = useQueryClient();
  const { data } = useQuery({ queryKey: ["resume-text"], queryFn: getResumeText });
  const [text, setText] = useState("");
  const [dirty, setDirty] = useState(false);
  const [importError, setImportError] = useState<string | null>(null);

  useEffect(() => {
    if (data !== undefined && !dirty) setText(data);
  }, [data, dirty]);

  const save = useMutation({
    mutationFn: (t: string) => saveResumeText(t),
    onSuccess: () => {
      setDirty(false);
      qc.invalidateQueries({ queryKey: ["resume-text"] });
    },
  });

  const importFromHh = useMutation({
    mutationFn: () => hhImportFirstResume(),
    onSuccess: (imported) => {
      setImportError(null);
      setText((prev) => (prev.trim() ? `${prev}\n\n${imported}` : imported));
      setDirty(true);
    },
    onError: (e) => setImportError(String(e)),
  });

  return (
    <div>
      <h1 className="page-title">Резюме</h1>
      <p className="page-subtitle">
        Этот текст используется ИИ как основа для подбора вакансий и генерации сопроводительных писем. Пишите свободным
        текстом: должность, ключевые навыки, опыт, достижения.
      </p>
      <div className="card">
        <div className="field-row" style={{ marginBottom: 12 }}>
          <button onClick={() => importFromHh.mutate()} disabled={importFromHh.isPending}>
            {importFromHh.isPending ? "Импорт..." : "Импортировать резюме с hh.ru"}
          </button>
          <button onClick={() => save.mutate(text)} disabled={save.isPending || !dirty}>
            Сохранить
          </button>
        </div>
        {importError && <p className="error-text">{importError}</p>}
        {save.isSuccess && !dirty && <p className="success-text">Сохранено</p>}
        <textarea
          style={{ width: "100%", minHeight: 420 }}
          value={text}
          onChange={(e) => {
            setText(e.target.value);
            setDirty(true);
          }}
        />
      </div>
    </div>
  );
}
