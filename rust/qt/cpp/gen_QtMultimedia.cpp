// Wygenerowane przez gen.py – nie edytować.
#include "most.h"

/*@QAudioOutput_new*/ E void* q_QAudioOutput_new() { return reg(new QAudioOutput()); }
/*@QAudioOutput_new_Object*/ E void* q_QAudioOutput_new_Object(void*a0) { return reg(new QAudioOutput((QObject*)a0)); }
/*@QAudioOutput_setVolume*/ E void q_QAudioOutput_setVolume(void*self, double a0) { ((QAudioOutput*)self)->setVolume(a0); }
/*@QMediaMetaData_new*/ E void* q_QMediaMetaData_new() { return new QMediaMetaData(); }
/*@QMediaMetaData_new_MediaMetaData*/ E void* q_QMediaMetaData_new_MediaMetaData(void*a0) { return new QMediaMetaData(*(QMediaMetaData*)a0); }
/*@QMediaMetaData_stringValue*/ E void* q_QMediaMetaData_stringValue(void*self, long long a0) { return new QString(((QMediaMetaData*)self)->stringValue(static_cast<QMediaMetaData::Key>(a0))); }
/*@QMediaMetaData_value*/ E void* q_QMediaMetaData_value(void*self, long long a0) { return new QString(tojson(((QMediaMetaData*)self)->value(static_cast<QMediaMetaData::Key>(a0)))); }
/*@QMediaMetaData_insert*/ E void q_QMediaMetaData_insert(void*self, long long a0, const char*a1, size_t n1) { ((QMediaMetaData*)self)->insert(static_cast<QMediaMetaData::Key>(a0), fromjson(a1,n1)); }
/*@QMediaMetaData_clone*/ E void* q_QMediaMetaData_clone(void*p) { return new QMediaMetaData(*(QMediaMetaData*)p); }
/*@QMediaMetaData_drop*/ E void q_QMediaMetaData_drop(void*p) { delete (QMediaMetaData*)p; }
/*@QMediaPlayer_new*/ E void* q_QMediaPlayer_new() { return reg(new QMediaPlayer()); }
/*@QMediaPlayer_stop*/ E void q_QMediaPlayer_stop(void*self) { ((QMediaPlayer*)self)->stop(); }
/*@QMediaPlayer_pause*/ E void q_QMediaPlayer_pause(void*self) { ((QMediaPlayer*)self)->pause(); }
/*@QMediaPlayer_play*/ E void q_QMediaPlayer_play(void*self) { ((QMediaPlayer*)self)->play(); }
/*@QMediaPlayer_metaData*/ E void* q_QMediaPlayer_metaData(void*self) { return new QMediaMetaData(((QMediaPlayer*)self)->metaData()); }
/*@QMediaPlayer_errorString*/ E void* q_QMediaPlayer_errorString(void*self) { return new QString(((QMediaPlayer*)self)->errorString()); }
/*@QMediaPlayer_error*/ E long long q_QMediaPlayer_error(void*self) { return (long long)(((QMediaPlayer*)self)->error()); }
/*@QMediaPlayer_position*/ E long long q_QMediaPlayer_position(void*self) { return (long long)(((QMediaPlayer*)self)->position()); }
/*@QMediaPlayer_playbackState*/ E long long q_QMediaPlayer_playbackState(void*self) { return (long long)(((QMediaPlayer*)self)->playbackState()); }
/*@QMediaPlayer_new_Object*/ E void* q_QMediaPlayer_new_Object(void*a0) { return reg(new QMediaPlayer((QObject*)a0)); }
/*@QMediaPlayer_setSource*/ E void q_QMediaPlayer_setSource(void*self, void*a0) { ((QMediaPlayer*)self)->setSource(*(QUrl*)a0); }
/*@QMediaPlayer_setPosition*/ E void q_QMediaPlayer_setPosition(void*self, long long a0) { ((QMediaPlayer*)self)->setPosition((int)a0); }
/*@QMediaPlayer_setAudioOutput*/ E void q_QMediaPlayer_setAudioOutput(void*self, void*a0) { ((QMediaPlayer*)self)->setAudioOutput((QAudioOutput*)a0); }
/*@QMediaPlayer_on_metaDataChanged*/ E void q_QMediaPlayer_on_metaDataChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMediaPlayer*)self), (&QMediaPlayer::metaDataChanged), ctx, mk0(d,f,r)); }
/*@QMediaPlayer_on_positionChanged*/ E void q_QMediaPlayer_on_positionChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMediaPlayer*)self), (&QMediaPlayer::positionChanged), ctx, mk1<int>(d,f,r)); }
/*@QMediaPlayer_on_durationChanged*/ E void q_QMediaPlayer_on_durationChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMediaPlayer*)self), (&QMediaPlayer::durationChanged), ctx, mk1<int>(d,f,r)); }
/*@QMediaPlayer_on_mediaStatusChanged*/ E void q_QMediaPlayer_on_mediaStatusChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMediaPlayer*)self), (&QMediaPlayer::mediaStatusChanged), ctx, mk1<QMediaPlayer::MediaStatus>(d,f,r)); }
/*@QMediaPlayer_on_playbackStateChanged*/ E void q_QMediaPlayer_on_playbackStateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMediaPlayer*)self), (&QMediaPlayer::playbackStateChanged), ctx, mk1<QMediaPlayer::PlaybackState>(d,f,r)); }
/*@QSoundEffect_new*/ E void* q_QSoundEffect_new() { return reg(new QSoundEffect()); }
/*@QSoundEffect_stop*/ E void q_QSoundEffect_stop(void*self) { ((QSoundEffect*)self)->stop(); }
/*@QSoundEffect_play*/ E void q_QSoundEffect_play(void*self) { ((QSoundEffect*)self)->play(); }
/*@QSoundEffect_status*/ E long long q_QSoundEffect_status(void*self) { return (long long)(((QSoundEffect*)self)->status()); }
/*@QSoundEffect_new_Object*/ E void* q_QSoundEffect_new_Object(void*a0) { return reg(new QSoundEffect((QObject*)a0)); }
/*@QSoundEffect_setVolume*/ E void q_QSoundEffect_setVolume(void*self, double a0) { ((QSoundEffect*)self)->setVolume(a0); }
/*@QSoundEffect_setSource*/ E void q_QSoundEffect_setSource(void*self, void*a0) { ((QSoundEffect*)self)->setSource(*(QUrl*)a0); }
