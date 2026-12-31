<template>
 <svg class="setup-gift" viewBox="0 0 220 170" fill="none" aria-hidden="true">
  <circle cx="110" cy="85" r="72" fill="var(--accent)" opacity=".065"/>
  <circle cx="110" cy="85" r="58" stroke="var(--accent)" stroke-opacity=".14" stroke-dasharray="3 7"/>
  <g class="gift-sparkles" stroke-linecap="round" stroke-width="3">
   <path d="M37 59l7 6M165 43l9-8M46 109l-8 4M171 104l6 9" stroke="var(--accent)"/>
   <path d="M68 28l-3 10M145 23l4 9M184 75l9-1" stroke="var(--dub-c-e9bc75)"/>
   <path d="M31 83h10m-5-5v10M184 53h10m-5-5v10" stroke="var(--dub-c-83bff1)"/>
   <circle cx="55" cy="47" r="3" fill="var(--dub-c-c4a6ee)" stroke="none"/>
   <circle cx="166" cy="80" r="3" fill="var(--accent)" stroke="none"/>
  </g>
  <g class="gift-box">
   <path d="M66 86h88v54a8 8 0 0 1-8 8H74a8 8 0 0 1-8-8z" fill="var(--surface)" stroke="var(--accent)" stroke-width="2.5"/>
   <path d="M102 86h16v62h-16z" fill="var(--accent)" opacity=".8"/>
   <path d="M66 111h88" stroke="var(--accent)" stroke-opacity=".18"/>
   <g class="gift-lid">
    <rect x="58" y="69" width="104" height="22" rx="6" fill="var(--accent)"/>
    <path d="M102 69h16v22h-16z" fill="var(--accent-text)" opacity=".25"/>
    <path d="M110 69C93 69 75 58 79 46c4-13 22-4 31 23Zm0 0c17 0 35-11 31-23-4-13-22-4-31 23Z" stroke="var(--accent)" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
   </g>
  </g>
 </svg>
</template>
<style scoped>
.setup-gift{display:block;width:220px;max-width:100%;height:auto;margin:0 auto}
.gift-box{transform-origin:110px 148px;animation:gift-arrival .65s cubic-bezier(.2,.8,.2,1) both}
.gift-lid{transform-origin:110px 80px;animation:gift-lift 2.8s .5s ease-in-out infinite}
.gift-sparkles{transform-origin:110px 85px;animation:gift-spark 2.8s .5s ease-in-out infinite}
@keyframes gift-arrival{from{transform:translateY(12px) scale(.93);opacity:0}to{transform:none;opacity:1}}
@keyframes gift-lift{0%,55%,100%{transform:none}22%{transform:translateY(-7px) rotate(-3deg)}}
@keyframes gift-spark{0%,100%{opacity:.55;transform:scale(.96)}25%{opacity:1;transform:scale(1.09)}60%{opacity:.8;transform:scale(1)}}
@media(prefers-reduced-motion:reduce){.gift-box,.gift-lid,.gift-sparkles{animation:none}}
</style>
