export type Point={time_ms:number;delay_ms:number;score:number;fine:boolean;accepted:boolean;outlier?:boolean;waveform?:boolean;previous_delay_ms?:number|null};
export type Report={cached?:boolean;status:'constant'|'drift'|'variable'|'uncertain';delay_ms:number|null;provisional_delay_ms?:number|null;stereo_recovery?:boolean;before_delay_ms:number|null;tempo:number|null;fps:string|null;score:number;precision_ms:number|null;spread_ms:number|null;linearity?:number|null;reference_ms:number;target_ms:number;points:Point[]};
export type SyncSettings={tools:{ffmpeg:string;eac3to:string;mkvmerge:string;qaac:string};qaac_quality:number;qaac_encoder_quality:number;keep_dialnorm?:boolean};

export function reportDelay(report:Report|null|undefined):number|null{return report?.delay_ms??report?.provisional_delay_ms??null;}
