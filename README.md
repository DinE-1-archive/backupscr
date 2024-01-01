A bash script for selectively copying files from one directory(source directory) to another directory(destination directory) specified by the user.

## Customising
Add/remove categories **(MIME file types)** in the **file_types array**(present in the starting portion of the script).

The files from the source directory **that come under the categories in the file_types array will be copied** from the source directory to the destination directory.
## Usage
script "source_directory_path" "destination_directory_path"
