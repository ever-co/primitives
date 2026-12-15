# Domain errors

Codes contain at most 80 ASCII uppercase letters, digits and underscores. Start with a letter. Underscores separate nonempty segments. Invalid codes throw a TypeError. Details are a frozen copy of a plain object of strings, booleans, finite numbers or null. A JSON error carries exactly the code, message and details.

The vectors check code validity. The serializer and invalid data tests cover the TypeScript boundary.
