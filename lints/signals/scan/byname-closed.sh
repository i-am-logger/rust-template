# The same kill by name after a string that ended (D5): a backslash in single quotes
# is only a backslash, so the quote after it closes the string.
echo 'a\'; env kill some-name
