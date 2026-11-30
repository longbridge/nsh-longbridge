// The gallery's one `Toaster`, at the root of the shell: the Toast page
// changes where it is, whether toasts show the "×" and which show the
// remaining-time bar.

import { signal, Text, View } from "nsh";
import { Progress, Toaster, type ToastPlacement } from "nsh-longbridge";

export const toasterPlacement = signal<ToastPlacement>("bottomRight");
export const toasterCloseButton = signal(false);
/** The `Toaster`'s `timer`: left out (`undefined`), on or off. */
export const toasterTimer = signal<boolean | undefined>(undefined);

export function GalleryToaster() {
  return (
    <Toaster
      placement={toasterPlacement()}
      closeButton={toasterCloseButton()}
      timer={toasterTimer()}
      renderContent={(entry) => <UploadContent title={entry.title} data={entry.data as UploadData} />}
    />
  );
}

/** What the Toast page's upload shows with (`data`): how far it is. */
export interface UploadData {
  progress: number;
  size: string;
}

/** The content of a toast shown with `data`: its title, a progress bar, a line under it. */
function UploadContent(props: { title: string; data: UploadData }) {
  return (
    <View class="gap-1.5">
      <Text class="font-medium">{props.title}</Text>
      <Progress value={props.data.progress} class="h-1.5" />
      <Text class="text-xs text-muted-foreground">{`${props.data.progress}% of ${props.data.size}`}</Text>
    </View>
  );
}
