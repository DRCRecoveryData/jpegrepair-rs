#include <stdio.h>
#include <stdlib.h>
#include <stddef.h>
#include <jpeglib.h>
#include "transupp.h"

j_decompress_ptr jr_create_decompress(void) {
    struct jpeg_decompress_struct *cinfo = calloc(1, sizeof(*cinfo));
    struct jpeg_error_mgr *jerr = malloc(sizeof(*jerr));
    cinfo->err = jpeg_std_error(jerr);
    jpeg_create_decompress(cinfo);
    return cinfo;
}

j_compress_ptr jr_create_compress(void) {
    struct jpeg_compress_struct *cinfo = calloc(1, sizeof(*cinfo));
    struct jpeg_error_mgr *jerr = malloc(sizeof(*jerr));
    cinfo->err = jpeg_std_error(jerr);
    jpeg_create_compress(cinfo);
    return cinfo;
}

void jr_destroy_decompress(j_decompress_ptr cinfo) {
    if (!cinfo) return;
    jpeg_destroy_decompress(cinfo);
    if (cinfo->err) free(cinfo->err);
    free(cinfo);
}

void jr_destroy_compress(j_compress_ptr cinfo) {
    if (!cinfo) return;
    jpeg_destroy_compress(cinfo);
    if (cinfo->err) free(cinfo->err);
    free(cinfo);
}

void jr_stdio_src(j_decompress_ptr cinfo, FILE *f) {
    jpeg_stdio_src(cinfo, f);
}

void jr_stdio_dest(j_compress_ptr cinfo, FILE *f) {
    jpeg_stdio_dest(cinfo, f);
}

int jr_read_header(j_decompress_ptr cinfo, int require_image) {
    return jpeg_read_header(cinfo, (boolean)require_image);
}

jvirt_barray_ptr *jr_read_coefficients(j_decompress_ptr cinfo) {
    return jpeg_read_coefficients(cinfo);
}

void jr_copy_critical_parameters(j_decompress_ptr src, j_compress_ptr dst) {
    jpeg_copy_critical_parameters(src, dst);
}

void jr_write_coefficients(j_compress_ptr cinfo, jvirt_barray_ptr *coef) {
    jpeg_write_coefficients(cinfo, coef);
}

void jr_finish_compress(j_compress_ptr cinfo) {
    jpeg_finish_compress(cinfo);
}

void jr_finish_decompress(j_decompress_ptr cinfo) {
    jpeg_finish_decompress(cinfo);
}

void jr_copy_markers_setup(j_decompress_ptr cinfo, int option) {
    jcopy_markers_setup(cinfo, (JCOPY_OPTION)option);
}

void jr_copy_markers_execute(j_decompress_ptr src, j_compress_ptr dst, int option) {
    jcopy_markers_execute(src, dst, (JCOPY_OPTION)option);
}

/* field access */
int jr_num_components(j_decompress_ptr cinfo) {
    return cinfo->num_components;
}

int jr_comp_h_samp(j_decompress_ptr cinfo, int ci) {
    return cinfo->comp_info[ci].h_samp_factor;
}

int jr_comp_v_samp(j_decompress_ptr cinfo, int ci) {
    return cinfo->comp_info[ci].v_samp_factor;
}

int jr_comp_height_blocks(j_decompress_ptr cinfo, int ci) {
    return (int)cinfo->comp_info[ci].height_in_blocks;
}

int jr_comp_width_blocks(j_decompress_ptr cinfo, int ci) {
    return (int)cinfo->comp_info[ci].width_in_blocks;
}

void *jr_access_virt_barray(j_decompress_ptr cinfo, jvirt_barray_ptr *coef_arrays, int ci, int v_samp_factor) {
    return (void *)cinfo->mem->access_virt_barray((j_common_ptr)cinfo, coef_arrays[ci], 0, v_samp_factor, TRUE);
}

void jr_mem_src(j_decompress_ptr cinfo, unsigned char *buffer, size_t size) {
    jpeg_mem_src(cinfo, buffer, size);
}

void jr_mem_dest(j_compress_ptr cinfo, unsigned char **outbuffer, size_t *outsize) {
    jpeg_mem_dest(cinfo, outbuffer, outsize);
}

void jr_free(void *p) {
    free(p);
}

