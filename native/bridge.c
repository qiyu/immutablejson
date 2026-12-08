#include "yyjson.h"

/* The pinned reader copies input into its own padded buffer (no INSITU flag). */
yyjson_doc *ij_parse(const char *input, size_t length) {
    return yyjson_read_opts((char *)input, length, NULL, NULL);
}
void ij_free(yyjson_doc *doc) {
    yyjson_doc_free(doc);
}
yyjson_val *ij_root(yyjson_doc *doc) {
    return yyjson_doc_get_root(doc);
}
