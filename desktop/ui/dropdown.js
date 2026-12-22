import { ICONS, createSvgIcon } from "./icons.js";

export function createCustomSelect({ root, trigger, valueEl, menu, options, onChange }) {
  let value = options[0] ? options[0].value : "";
  let open = false;
  let highlighted = -1;
  const optionButtons = [];

  function renderOptions() {
    menu.replaceChildren();
    optionButtons.length = 0;
    options.forEach((opt, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "custom-select-option";
      btn.setAttribute("role", "option");
      const isSelected = opt.value === value;
      btn.classList.toggle("selected", isSelected);
      btn.setAttribute("aria-selected", String(isSelected));
      const label = document.createElement("span");
      label.textContent = opt.label;
      const check = document.createElement("span");
      check.className = "custom-select-check";
      check.append(createSvgIcon(ICONS.check));
      btn.append(label, check);
      btn.addEventListener("mouseenter", () => setHighlighted(idx));
      btn.addEventListener("click", (event) => {
        event.stopPropagation();
        choose(opt.value);
      });
      optionButtons.push(btn);
      menu.append(btn);
    });
  }

  function setHighlighted(idx) {
    highlighted = idx;
    optionButtons.forEach((btn, i) => {
      btn.classList.toggle("highlighted", i === highlighted);
    });
  }

  function setValue(next) {
    const match = options.find((opt) => opt.value === next);
    if (!match) return;
    value = match.value;
    root.dataset.value = value;
    valueEl.textContent = match.label;
    optionButtons.forEach((btn, i) => {
      const selected = options[i].value === value;
      btn.classList.toggle("selected", selected);
      btn.setAttribute("aria-selected", String(selected));
    });
  }

  function openMenu() {
    if (open) return;
    open = true;
    root.classList.add("open");
    menu.hidden = false;
    trigger.setAttribute("aria-expanded", "true");
    const activeIdx = Math.max(0, options.findIndex((opt) => opt.value === value));
    setHighlighted(activeIdx);
  }

  function closeMenu() {
    if (!open) return;
    open = false;
    root.classList.remove("open");
    menu.hidden = true;
    trigger.setAttribute("aria-expanded", "false");
    setHighlighted(-1);
  }

  function choose(next) {
    const changed = next !== value;
    setValue(next);
    closeMenu();
    trigger.focus();
    if (changed && onChange) {
      onChange(next);
    }
  }

  trigger.addEventListener("click", (event) => {
    event.stopPropagation();
    if (open) closeMenu();
    else openMenu();
  });

  trigger.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (!open) openMenu();
      else setHighlighted((highlighted + 1) % options.length);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (!open) openMenu();
      else setHighlighted(highlighted <= 0 ? options.length - 1 : highlighted - 1);
    } else if (event.key === "Enter" || event.key === " ") {
      if (open && highlighted >= 0) {
        event.preventDefault();
        choose(options[highlighted].value);
      } else if (!open) {
        event.preventDefault();
        openMenu();
      }
    } else if (event.key === "Escape" && open) {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
    }
  });

  renderOptions();
  setValue(value);

  return {
    setValue,
    close: closeMenu,
    isOpen: () => open,
    contains: (target) => root.contains(target),
  };
}
