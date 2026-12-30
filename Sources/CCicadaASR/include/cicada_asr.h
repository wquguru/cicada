#ifndef CICADA_ASR_H
#define CICADA_ASR_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct CicadaAsrEngine CicadaAsrEngine;

typedef struct CicadaAsrConfig {
    const char *models_dir;
    const char *lang;
    const char *candidates_csv;
    uint32_t threads;
    uint32_t beam;
    int32_t low_cpu;
    int32_t phrases;
    uint32_t sample_rate;
} CicadaAsrConfig;

CicadaAsrEngine *cicada_asr_create(const CicadaAsrConfig *cfg, char *err, size_t err_len);
void cicada_asr_destroy(CicadaAsrEngine *engine);

size_t cicada_asr_push_audio(CicadaAsrEngine *engine, const float *pcm, size_t count, uint32_t sample_rate);
void cicada_asr_set_context(CicadaAsrEngine *engine, const char *title, const char *description, const char *caption, float score);
void cicada_asr_finalize(CicadaAsrEngine *engine);
void cicada_asr_finish(CicadaAsrEngine *engine);
void cicada_asr_cancel(CicadaAsrEngine *engine);

char *cicada_asr_next_event(CicadaAsrEngine *engine, uint32_t timeout_ms);
void cicada_asr_free_string(char *s);

uint32_t cicada_asr_chunk_ms(const CicadaAsrEngine *engine);
uint64_t cicada_asr_dropped_samples(const CicadaAsrEngine *engine);

char *cicada_asr_transcribe_pcm(const char *models_dir,
                                const char *lang,
                                const float *pcm,
                                size_t count,
                                uint32_t sample_rate,
                                uint32_t threads,
                                uint32_t beam,
                                const char *context_title,
                                char *err,
                                size_t err_len);

int32_t cicada_asr_detect_lang(const char *models_dir,
                               const float *pcm,
                               size_t count,
                               uint32_t sample_rate,
                               const char *candidates_csv,
                               uint32_t threads,
                               char *out_lang,
                               size_t out_len,
                               float *out_prob);

#ifdef __cplusplus
}
#endif

#endif
