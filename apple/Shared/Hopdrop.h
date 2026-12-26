#pragma once

// Send a JSON command, get JSON back. See bridge/src/app.rs.
char *_Nonnull hopdrop_call(const char *_Nonnull command);
void hopdrop_free(char *_Nonnull text);
