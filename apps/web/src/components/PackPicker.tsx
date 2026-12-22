import type { ChangeEvent } from "react";

interface PackPickerProps {
  /** True while the core is loading or a pack is being checked. */
  disabled: boolean;
  /** Called with the files of the picked folder. */
  onPick: (files: File[]) => void;
}

export function PackPicker({ disabled, onPick }: PackPickerProps) {
  const handleChange = (event: ChangeEvent<HTMLInputElement>) => {
    const input = event.currentTarget;
    // Copy the list first: clearing the input empties the live FileList.
    const files = Array.from(input.files ?? []);
    // Clear the input so picking the same folder again still triggers a change.
    input.value = "";
    if (files.length > 0) {
      onPick(files);
    }
  };

  return (
    <section className="frame">
      <label className="picker-label" htmlFor="pack-folder">
        Choose a pack folder
      </label>
      <input
        id="pack-folder"
        type="file"
        webkitdirectory=""
        multiple
        disabled={disabled}
        aria-describedby="pack-folder-hint"
        onChange={handleChange}
      />
      <p id="pack-folder-hint" className="hint">
        Pick the folder that contains <code>manifest.json</code>. Your browser may call this
        uploading, but nothing is sent anywhere. The files are read on your machine and never leave
        it.
      </p>
    </section>
  );
}
