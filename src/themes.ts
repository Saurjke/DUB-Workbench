export type Appearance='dark'|'light';
export const themes = [
 {id:'mint',name:'Мятный',color:'#55d2b4',light:'#087e68'},
 {id:'blue',name:'Голубой',color:'#76b9f3',light:'#1769b3'},
 {id:'lavender',name:'Лавандовый',color:'#b6a1f0',light:'#7451bb'},
 {id:'rose',name:'Розовый',color:'#f2a0bf',light:'#b92f69'},
 {id:'amber',name:'Янтарный',color:'#f2c16c',light:'#9b5907'},
 {id:'lime',name:'Лаймовый',color:'#b9d979',light:'#567b17'},
 {id:'coral',name:'Коралловый',color:'#f3997f',light:'#b54728'},
 {id:'slate',name:'Серебристый',color:'#b1c3d6',light:'#526b85'}
] as const;
function mode():Appearance{return document.documentElement.dataset.appearance==='light'?'light':'dark'}
export function previewTheme(appearance:Appearance,id:string){
 const theme=themes.find(t=>t.id===id)??themes[0];
 document.documentElement.dataset.appearance=appearance;
 document.documentElement.style.setProperty('--accent',appearance==='light'?theme.light:theme.color);
 document.documentElement.style.setProperty('--accent-text',appearance==='light'?'#fff':'#10191b');
 return theme.id;
}
export function setTheme(id:string){
 const appearance=mode(),validId=previewTheme(appearance,id);
 try{localStorage.setItem('dub-theme-'+appearance,validId);if(appearance==='dark')localStorage.setItem('dub-theme',validId)}catch{}
 return validId;
}
export function initialTheme(){try{return setTheme(localStorage.getItem('dub-theme-'+mode())??(mode()==='dark'?localStorage.getItem('dub-theme'):null)??'mint')}catch{return setTheme('mint')}}
export function setAppearance(value:Appearance){document.documentElement.dataset.appearance=value;try{localStorage.setItem('dub-appearance',value)}catch{}initialTheme();return value}
export function initialAppearance(){try{return setAppearance(localStorage.getItem('dub-appearance')==='light'?'light':'dark')}catch{return setAppearance('dark')}}
