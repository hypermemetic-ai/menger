<!-- NOTES-24: what a visitor, signed out, gets at `/n/<id>` and `/t/<uid>` while the thing is public (the shell
     serves the app there with its route `#/shared`): shared-thing and nothing else, no top, no palette. -->
<script module>
  export const uses = [];
</script>

<script>
  import SharedThing from "plexus-ui:shared-thing";
  let { sheet = null } = $props();
</script>

<section class="page page-shared"><SharedThing {sheet}/></section>

<style>
  .page-shared { height: 100vh; height: calc(100dvh - var(--foot, 0px)); }
</style>
