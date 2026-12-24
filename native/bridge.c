#include "yyjson.h"

/* The pinned reader copies input into its own padded buffer (no INSITU flag). */
yyjson_doc *ij_parse(const char *input, size_t length, yyjson_read_err *err) {
    return yyjson_read_opts((char *)input, length, NULL, err);
}
bool ij_out_of_memory(const yyjson_read_err *err) {
    return err->code == YYJSON_READ_ERROR_MEMORY_ALLOCATION;
}
void ij_free(yyjson_doc *doc) {
    yyjson_doc_free(doc);
}
yyjson_val *ij_root(yyjson_doc *doc) {
    return yyjson_doc_get_root(doc);
}
