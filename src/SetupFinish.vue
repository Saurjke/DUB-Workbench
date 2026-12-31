<template>
 <svg class="setup-finish-art" width="116" height="116" viewBox="0 0 116 116" fill="none" aria-hidden="true">
  <circle cx="58" cy="58" r="44" fill="currentColor" opacity=".07"/>
  <circle class="finish-orbit" cx="58" cy="58" r="46" stroke="currentColor" stroke-opacity=".25" stroke-dasharray="3 7"/>
  <circle cx="58" cy="58" r="34" fill="currentColor" opacity=".13"/>
  <circle class="finish-ring" cx="58" cy="58" r="30" stroke="currentColor" stroke-width="2.5"/>
  <path class="finish-check" d="M43 58l10 10 20-21" stroke="currentColor" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>
  <g class="finish-spark" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M17 25v10m-5-5h10M94 15v12m-6-6h12M98 85v10m-5-5h10M18 88v7m-3.5-3.5h7"/><circle cx="79" cy="105" r="2" fill="currentColor" stroke="none"/><circle cx="40" cy="9" r="2" fill="currentColor" stroke="none"/></g>
 </svg>
</template>
<style scoped>
.setup-finish-art{color:var(--accent);overflow:visible}
.finish-ring{transform-origin:58px 58px;animation:finish-ring-in 450ms cubic-bezier(.2,.8,.2,1) both}
.finish-check{stroke-dasharray:44;stroke-dashoffset:0;animation:finish-check-in 480ms 180ms ease-out both}
.finish-spark{transform-origin:58px 58px;animation:finish-spark-in 650ms 350ms ease-out both}
.finish-orbit{transform-origin:58px 58px;animation:finish-orbit-in 1.1s ease-out both}
@keyframes finish-ring-in{from{transform:scale(.75);opacity:0}to{transform:scale(1);opacity:1}}
@keyframes finish-check-in{from{stroke-dashoffset:44}to{stroke-dashoffset:0}}
@keyframes finish-spark-in{from{transform:scale(.7);opacity:0}to{transform:scale(1);opacity:.85}}
@keyframes finish-orbit-in{from{transform:rotate(-30deg);opacity:0}to{transform:rotate(0);opacity:1}}
@media(prefers-reduced-motion:reduce){.finish-ring,.finish-check,.finish-spark,.finish-orbit{animation:none}}
.motion-off .finish-ring,.motion-off .finish-check,.motion-off .finish-spark,.motion-off .finish-orbit{animation:none}
</style>
