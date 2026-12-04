<!-- A ticket question's controls backed by a single watched canvas record. -->
<script module>
  export const uses = [];

  // Keep the Markdown reader's distinction between a declaration and an example
  // in code or a comment. Offsets are private to this read of this prose section.
  export function messageQuestions(source, markdown) {
    if (!/<m-input[\s>]/i.test(source)) return [];
    const attr = "data-pos-"+crypto.randomUUID();
    const marked = source.replace(/<m-input(?=[\s>])|<\/m-input\s*>/gi, (tag, offset) =>
      tag[1] === "/" ? '<m-end '+attr+'="'+(offset+tag.length)+'"></m-end>'+tag : tag+' '+attr+'="'+offset+'"');
    const template = document.createElement("template");
    template.innerHTML = markdown(marked);
    const questions = [];
    const words = el => el?.textContent.replace(/\s+/g," ").trim();
    for (const el of template.content.querySelectorAll("m-input["+attr+"]")) {
      const own = selector => [...el.querySelectorAll(selector)].filter(child => child.closest("m-input") === el);
      const end = own("m-end["+attr+"]")[0];
      if (!end) continue;
      const choices = own("m-option,m-choice");
      const kind = el.getAttribute("kind")?.trim().toLowerCase() || (choices.length ? "choice" : "text");
      if (!["choice","multi","text"].includes(kind)) continue;
      const options = [];
      for (const choice of choices) {
        const name = choice.getAttribute("name")?.trim(), label = words(choice);
        const declared = choice.getAttribute("value")?.trim();
        const value = declared || name || label;
        if (!value || options.some(o => o.value === value)) continue;
        options.push({value, label:(choice.localName === "m-choice" ? label : name || declared) || label || value,
          recommended:choice.hasAttribute("recommended")});
      }
      if (kind !== "text" && !options.length) continue;
      questions.push({from:Number(el.getAttribute(attr)), to:Number(end.getAttribute(attr)), input:{
        id:el.getAttribute("data-id")?.trim(), question:words(own("m-question")[0]), kind, options,
        recommendation:words(own("m-recommendation")[0]) || options.find(o => o.recommended)?.label
      }});
    }
    return questions;
  }
</script>

<script>
  import { bus } from "plexus-ui/host";
  import ConfirmContent, { positionOf } from "./confirm-content.svelte";
  import QuestionCard from "./question-card.svelte";
  let { input, record, channel, comment, message, access } = $props();
  const b = bus();
  let draft = $state(), checks = $state(), pending = $state(""), error = $state("");
  const written = $derived(input.kind === "multi" ? Array.isArray(record?.value) && record.value.every(v => typeof v === "string") :
    typeof record?.value === "string");
  const options = $derived(checks ?? (written && input.kind === "multi" ? record.value : []));
  const value = $derived(input.kind === "multi" ? {type:"multi", options:record?.value} :
    input.kind === "choice" ? {type:"choice", option:record?.value} : {type:"text", text:record?.value});
  const i = $derived({...input, state:written ? "answered" : "open",
    answer:written ? {value, name:record.by || "no name",
      at:Number.isFinite(new Date(record.at).getTime()) ? record.at : null} : null});
  const disabled = $derived(access !== "write" || !!pending);
  const reason = $derived(access === "read" ? "You can read this note. Editing access is required to answer." :
    access !== "write" ? "Checking editing access…" : error);
  function save(value) {
    if (disabled) return;
    if (input.kind === "text" && value !== null && !value.trim()) { error = "Write an answer before saving."; return; }
    pending = crypto.randomUUID();
    error = "";
    b.emit(channel, {id:comment, message, input:input.id, action:"answer", value, request:pending});
  }
  $effect(() => b.on(channel+".saved", e => {
    if (!pending || e.request !== pending) return;
    error = e.error || "";
    if (!error) { draft = undefined; checks = undefined; }
    pending = "";
  }));
  const textValue = () => draft ?? (written && input.kind === "text" ? record.value : "");
  const reply = () => save(textValue());
  let clearing = $state.raw(null);
  let focused = $state(false);
  $effect(() => {
    if (!focused) return;
    const send = {to:reply, label:"Save the answer", only:true, in_inputs:true};
    return b.keys({"ctrl+enter":send, "meta+enter":send});
  });
</script>

<QuestionCard {i} message {disabled} {reason} {options} onreplyfocus={() => focused = true} onreplyblur={() => focused = false}
  bind:text={textValue, v => draft = v}
  ticked={(_, v) => options.includes(v)} tick={(_, v) => checks = options.includes(v) ? options.filter(x => x !== v) : [...options,v]}
  answer={(_, a) => save(a.type === "multi" ? input.options.map(o => o.value).filter(v => a.options.includes(v)) : a.option)} {reply} clear={(_,e) => clearing=positionOf(e.currentTarget)}/>

{#if clearing && written}
  <ConfirmContent at={clearing} words="Clear the saved answer to this question?" cancel={()=>clearing=null} accept={()=>{clearing=null; save(null);}}/>
{/if}
