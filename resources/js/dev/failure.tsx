export function Failure({ message }: { message: string }) {
    return (
        <p role="alert" className="text-destructive">
            {message}
        </p>
    );
}
